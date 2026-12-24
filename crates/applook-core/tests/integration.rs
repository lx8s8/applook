//! 端到端全格式集成测试：构造真实的二进制 APK(AXML+ARSC)、AAB(Protobuf)、APKM、IPA(bplist+CgBI+mobileprovision)、HAP、MSIX、NUPKG 夹具验证

use std::ffi::{CStr, CString};
use std::fs::{self, File};
use std::io::{Cursor, Write};
use std::path::PathBuf;

use flate2::write::DeflateEncoder;
use flate2::Compression;
use image::{ImageFormat, Rgba, RgbaImage};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use applook_core::model::PackageKind;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("applook_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn make_standard_png(r: u8, g: u8, b: u8) -> Vec<u8> {
    let mut img = RgbaImage::new(8, 8);
    for px in img.pixels_mut() {
        *px = Rgba([r, g, b, 255]);
    }
    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

/// 构造标准苹果 CgBI 魔改 PNG（CgBI chunk + raw deflate + BGRA 预乘 Alpha）
fn make_cgbi_png(r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let width = 4u32;
    let height = 4u32;
    let mut out = Vec::new();
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let push_chunk = |dst: &mut Vec<u8>, ctype: &[u8; 4], data: &[u8]| {
        dst.extend_from_slice(&(data.len() as u32).to_be_bytes());
        dst.extend_from_slice(ctype);
        dst.extend_from_slice(data);
        let mut h = crc32fast::Hasher::new();
        h.update(ctype);
        h.update(data);
        dst.extend_from_slice(&h.finalize().to_be_bytes());
    };

    // 1. 苹果专有 CgBI chunk
    push_chunk(&mut out, b"CgBI", &[0x50, 0x00, 0x20, 0x06]);

    // 2. IHDR (8-bit RGBA)
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut out, b"IHDR", &ihdr);

    // 3. 构造 BGRA 预乘扫描行并使用 raw deflate 压缩
    let pr = ((r as u32 * a as u32) / 255) as u8;
    let pg = ((g as u32 * a as u32) / 255) as u8;
    let pb = ((b as u32 * a as u32) / 255) as u8;
    let mut raw_scan = Vec::new();
    for _ in 0..height {
        raw_scan.push(0u8); // filter = None
        for _ in 0..width {
            raw_scan.extend_from_slice(&[pb, pg, pr, a]);
        }
    }
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&raw_scan).unwrap();
    let deflated = enc.finish().unwrap();
    push_chunk(&mut out, b"IDAT", &deflated);

    // 4. IEND
    push_chunk(&mut out, b"IEND", &[]);
    out
}

/// 构造 UTF-8 StringPool Chunk（AXML 与 ARSC 共用）
fn build_string_pool(strings: &[&str]) -> Vec<u8> {
    let mut offsets = Vec::new();
    let mut blob = Vec::new();
    for s in strings {
        offsets.push(blob.len() as u32);
        let utf16_len = s.encode_utf16().count();
        let utf8_bytes = s.as_bytes();
        assert!(utf16_len < 128 && utf8_bytes.len() < 128);
        blob.push(utf16_len as u8);
        blob.push(utf8_bytes.len() as u8);
        blob.extend_from_slice(utf8_bytes);
        blob.push(0);
    }
    while blob.len() % 4 != 0 {
        blob.push(0);
    }

    let header_size = 28u16;
    let strings_start = (header_size as usize + offsets.len() * 4) as u32;
    let total_size = strings_start + blob.len() as u32;

    let mut chunk = Vec::new();
    chunk.extend_from_slice(&0x0001u16.to_le_bytes()); // RES_STRING_POOL_TYPE
    chunk.extend_from_slice(&header_size.to_le_bytes());
    chunk.extend_from_slice(&total_size.to_le_bytes());
    chunk.extend_from_slice(&(strings.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&0u32.to_le_bytes()); // styleCount
    chunk.extend_from_slice(&(1u32 << 8).to_le_bytes()); // UTF8_FLAG
    chunk.extend_from_slice(&strings_start.to_le_bytes());
    chunk.extend_from_slice(&0u32.to_le_bytes()); // stylesStart
    for off in offsets {
        chunk.extend_from_slice(&off.to_le_bytes());
    }
    chunk.extend_from_slice(&blob);
    chunk
}

/// 构造二进制 AXML AndroidManifest.xml
fn build_sample_axml() -> Vec<u8> {
    let strings = [
        "manifest",                        // 0
        "package",                         // 1
        "com.example.applook.demo",        // 2
        "versionName",                     // 3
        "2.4.1",                           // 4
        "versionCode",                     // 5
        "uses-sdk",                        // 6
        "minSdkVersion",                   // 7
        "targetSdkVersion",                // 8
        "uses-permission",                 // 9
        "name",                            // 10
        "android.permission.INTERNET",     // 11
        "application",                     // 12
        "label",                           // 13
        "icon",                            // 14
        "debuggable",                      // 15
        "activity",                        // 16
        ".MainActivity",                   // 17
        "intent-filter",                   // 18
        "action",                          // 19
        "android.intent.action.MAIN",      // 20
        "category",                        // 21
        "android.intent.category.LAUNCHER",// 22
    ];
    let pool = build_string_pool(&strings);

    let make_start = |name_idx: u32, attrs: &[(u32, i32, u8, u32)]| -> Vec<u8> {
        let header_size = 16u16;
        let body_size = 20 + attrs.len() * 20;
        let chunk_size = (header_size as usize + body_size) as u32;
        let mut c = Vec::new();
        c.extend_from_slice(&0x0102u16.to_le_bytes());
        c.extend_from_slice(&header_size.to_le_bytes());
        c.extend_from_slice(&chunk_size.to_le_bytes());
        c.extend_from_slice(&1u32.to_le_bytes()); // line
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // comment
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // ns
        c.extend_from_slice(&name_idx.to_le_bytes());
        c.extend_from_slice(&20u16.to_le_bytes()); // attrStart
        c.extend_from_slice(&20u16.to_le_bytes()); // attrSize
        c.extend_from_slice(&(attrs.len() as u16).to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes()); // idIndex
        c.extend_from_slice(&0u16.to_le_bytes()); // classIndex
        c.extend_from_slice(&0u16.to_le_bytes()); // styleIndex
        for &(aname, raw, vtype, vdata) in attrs {
            c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // ns
            c.extend_from_slice(&aname.to_le_bytes());
            c.extend_from_slice(&raw.to_le_bytes());
            c.extend_from_slice(&8u16.to_le_bytes()); // Res_value size
            c.push(0); // res0
            c.push(vtype);
            c.extend_from_slice(&vdata.to_le_bytes());
        }
        c
    };

    let make_end = |name_idx: u32| -> Vec<u8> {
        let mut c = Vec::new();
        c.extend_from_slice(&0x0103u16.to_le_bytes());
        c.extend_from_slice(&16u16.to_le_bytes());
        c.extend_from_slice(&24u32.to_le_bytes());
        c.extend_from_slice(&1u32.to_le_bytes());
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        c.extend_from_slice(&name_idx.to_le_bytes());
        c
    };

    let mut body = Vec::new();
    body.extend_from_slice(&pool);
    // <manifest package="com.example.applook.demo" versionName="2.4.1" versionCode="241">
    body.extend_from_slice(&make_start(
        0,
        &[(1, 2, 0x03, 2), (3, 4, 0x03, 4), (5, -1, 0x10, 241)],
    ));
    // <uses-sdk minSdkVersion="26" targetSdkVersion="35"/>
    body.extend_from_slice(&make_start(6, &[(7, -1, 0x10, 26), (8, -1, 0x10, 35)]));
    body.extend_from_slice(&make_end(6));
    // <uses-permission name="android.permission.INTERNET"/>
    body.extend_from_slice(&make_start(9, &[(10, 11, 0x03, 11)]));
    body.extend_from_slice(&make_end(9));
    // <application label="@0x7f010000" icon="@0x7f020000" debuggable="true">
    body.extend_from_slice(&make_start(
        12,
        &[
            (13, -1, 0x01, 0x7f01_0000),
            (14, -1, 0x01, 0x7f02_0000),
            (15, -1, 0x12, 1),
        ],
    ));
    // <activity name=".MainActivity"><intent-filter><action MAIN/><category LAUNCHER/></intent-filter></activity>
    body.extend_from_slice(&make_start(16, &[(10, 17, 0x03, 17)]));
    body.extend_from_slice(&make_start(18, &[]));
    body.extend_from_slice(&make_start(19, &[(10, 20, 0x03, 20)]));
    body.extend_from_slice(&make_end(19));
    body.extend_from_slice(&make_start(21, &[(10, 22, 0x03, 22)]));
    body.extend_from_slice(&make_end(21));
    body.extend_from_slice(&make_end(18));
    body.extend_from_slice(&make_end(16));
    body.extend_from_slice(&make_end(12));
    body.extend_from_slice(&make_end(0));

    let total = (8 + body.len()) as u32;
    let mut xml = Vec::new();
    xml.extend_from_slice(&0x0003u16.to_le_bytes()); // RES_XML_TYPE
    xml.extend_from_slice(&8u16.to_le_bytes());
    xml.extend_from_slice(&total.to_le_bytes());
    xml.extend_from_slice(&body);
    xml
}

/// 构造最小 resources.arsc：0x7f010000 -> "AppLook Demo", 0x7f020000 -> "res/mipmap-xxxhdpi/ic_launcher.png"
fn build_sample_arsc() -> Vec<u8> {
    let global_pool = build_string_pool(&["AppLook Demo", "res/mipmap-xxxhdpi/ic_launcher.png"]);

    let make_type_chunk = |type_id: u8, density: u16, str_idx: u32| -> Vec<u8> {
        let header_size = 68u16; // 20 + 48 byte config
        let entries_start = header_size as u32 + 4; // 1 entry offset (u32)
        let entry_bytes_len = 8 + 8; // ResTable_entry (8) + Res_value (8)
        let chunk_size = entries_start + entry_bytes_len;

        let mut t = Vec::new();
        t.extend_from_slice(&0x0201u16.to_le_bytes()); // RES_TABLE_TYPE_TYPE
        t.extend_from_slice(&header_size.to_le_bytes());
        t.extend_from_slice(&chunk_size.to_le_bytes());
        t.push(type_id);
        t.push(0); // flags
        t.extend_from_slice(&0u16.to_le_bytes()); // reserved
        t.extend_from_slice(&1u32.to_le_bytes()); // entryCount
        t.extend_from_slice(&entries_start.to_le_bytes());
        // ResTable_config (48 bytes)
        let mut cfg = [0u8; 48];
        cfg[0..4].copy_from_slice(&48u32.to_le_bytes());
        cfg[16..18].copy_from_slice(&density.to_le_bytes()); // offset 20 + 16 = 36
        t.extend_from_slice(&cfg);
        // entry offset[0] = 0
        t.extend_from_slice(&0u32.to_le_bytes());
        // ResTable_entry: size=8, flags=0, key=0
        t.extend_from_slice(&8u16.to_le_bytes());
        t.extend_from_slice(&0u16.to_le_bytes());
        t.extend_from_slice(&0u32.to_le_bytes());
        // Res_value: size=8, res0=0, type=STRING(0x03), data=str_idx
        t.extend_from_slice(&8u16.to_le_bytes());
        t.push(0);
        t.push(0x03);
        t.extend_from_slice(&str_idx.to_le_bytes());
        t
    };

    let t1 = make_type_chunk(1, 0, 0);
    let t2 = make_type_chunk(2, 640, 1);

    let pkg_header = 288u16;
    let pkg_size = pkg_header as u32 + t1.len() as u32 + t2.len() as u32;
    let mut pkg = vec![0u8; pkg_header as usize];
    pkg[0..2].copy_from_slice(&0x0200u16.to_le_bytes());
    pkg[2..4].copy_from_slice(&pkg_header.to_le_bytes());
    pkg[4..8].copy_from_slice(&pkg_size.to_le_bytes());
    pkg[8..12].copy_from_slice(&0x7fu32.to_le_bytes());
    pkg.extend_from_slice(&t1);
    pkg.extend_from_slice(&t2);

    let table_size = 12 + global_pool.len() as u32 + pkg.len() as u32;
    let mut table = Vec::new();
    table.extend_from_slice(&0x0002u16.to_le_bytes()); // RES_TABLE_TYPE
    table.extend_from_slice(&12u16.to_le_bytes());
    table.extend_from_slice(&table_size.to_le_bytes());
    table.extend_from_slice(&1u32.to_le_bytes()); // packageCount
    table.extend_from_slice(&global_pool);
    table.extend_from_slice(&pkg);
    table
}

/// Protobuf 编码辅助函数（用于构造真实 AAB 测试夹具）
fn pb_varint(out: &mut Vec<u8>, mut v: u64) {
    loop {
        let mut b = (v & 0x7F) as u8;
        v >>= 7;
        if v != 0 {
            b |= 0x80;
        }
        out.push(b);
        if v == 0 {
            break;
        }
    }
}
fn pb_bytes(out: &mut Vec<u8>, field: u32, data: &[u8]) {
    pb_varint(out, ((field as u64) << 3) | 2);
    pb_varint(out, data.len() as u64);
    out.extend_from_slice(data);
}
fn pb_u32(out: &mut Vec<u8>, field: u32, val: u32) {
    pb_varint(out, ((field as u64) << 3) | 0);
    pb_varint(out, val as u64);
}

fn build_sample_aab_manifest_pb() -> Vec<u8> {
    let make_attr = |name: &str, value: &str| -> Vec<u8> {
        let mut a = Vec::new();
        pb_bytes(&mut a, 2, name.as_bytes());
        pb_bytes(&mut a, 3, value.as_bytes());
        a
    };
    let make_elem = |name: &str, attrs: &[(&str, &str)], children: &[Vec<u8>]| -> Vec<u8> {
        let mut e = Vec::new();
        pb_bytes(&mut e, 2, name.as_bytes());
        for &(k, v) in attrs {
            pb_bytes(&mut e, 3, &make_attr(k, v));
        }
        for c in children {
            let mut node = Vec::new();
            pb_bytes(&mut node, 1, c);
            pb_bytes(&mut e, 4, &node);
        }
        e
    };

    let uses_sdk = make_elem("uses-sdk", &[("minSdkVersion", "24"), ("targetSdkVersion", "35")], &[]);
    let perm = make_elem("uses-permission", &[("name", "android.permission.CAMERA")], &[]);
    let app = make_elem("application", &[("label", "@string/app_name"), ("icon", "@mipmap/ic_launcher")], &[]);
    let manifest = make_elem(
        "manifest",
        &[("package", "com.example.bundle"), ("versionName", "3.0.0"), ("versionCode", "300")],
        &[uses_sdk, perm, app],
    );
    let mut root_node = Vec::new();
    pb_bytes(&mut root_node, 1, &manifest);
    root_node
}

fn build_sample_aab_resources_pb() -> Vec<u8> {
    let make_entry = |id: u32, name: &str, text: Option<&str>, file: Option<&str>| -> Vec<u8> {
        let mut entry = Vec::new();
        let mut eid = Vec::new();
        pb_u32(&mut eid, 1, id);
        pb_bytes(&mut entry, 1, &eid);
        pb_bytes(&mut entry, 2, name.as_bytes());

        let mut item = Vec::new();
        if let Some(t) = text {
            let mut s = Vec::new();
            pb_bytes(&mut s, 1, t.as_bytes());
            pb_bytes(&mut item, 2, &s);
        }
        if let Some(f) = file {
            let mut fr = Vec::new();
            pb_bytes(&mut fr, 1, f.as_bytes());
            pb_bytes(&mut item, 5, &fr);
        }
        let mut val = Vec::new();
        pb_bytes(&mut val, 4, &item);
        let mut cv = Vec::new();
        pb_bytes(&mut cv, 2, &val);
        pb_bytes(&mut entry, 5, &cv);
        entry
    };

    let mut ty_str = Vec::new();
    let mut tid1 = Vec::new();
    pb_u32(&mut tid1, 1, 1);
    pb_bytes(&mut ty_str, 1, &tid1);
    pb_bytes(&mut ty_str, 2, b"string");
    pb_bytes(&mut ty_str, 3, &make_entry(0, "app_name", Some("BundleApp"), None));

    let mut ty_mip = Vec::new();
    let mut tid2 = Vec::new();
    pb_u32(&mut tid2, 1, 2);
    pb_bytes(&mut ty_mip, 1, &tid2);
    pb_bytes(&mut ty_mip, 2, b"mipmap");
    pb_bytes(
        &mut ty_mip,
        3,
        &make_entry(0, "ic_launcher", None, Some("res/mipmap-xxxhdpi/ic_launcher.png")),
    );

    let mut pkg = Vec::new();
    let mut pid = Vec::new();
    pb_u32(&mut pid, 1, 0x7f);
    pb_bytes(&mut pkg, 1, &pid);
    pb_bytes(&mut pkg, 3, &ty_str);
    pb_bytes(&mut pkg, 3, &ty_mip);

    let mut table = Vec::new();
    pb_bytes(&mut table, 2, &pkg);
    table
}

fn write_sample_apk(path: &PathBuf) {
    let file = File::create(path).unwrap();
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default();

    zip.start_file("AndroidManifest.xml", opts).unwrap();
    zip.write_all(&build_sample_axml()).unwrap();

    zip.start_file("resources.arsc", opts).unwrap();
    zip.write_all(&build_sample_arsc()).unwrap();

    zip.start_file("res/mipmap-xxxhdpi/ic_launcher.png", opts).unwrap();
    zip.write_all(&make_standard_png(40, 180, 99)).unwrap();

    zip.start_file("lib/arm64-v8a/libnative.so", opts).unwrap();
    zip.write_all(b"\x7fELF").unwrap();

    zip.finish().unwrap();
}

#[test]
fn test_apk_and_apkm_and_ffi() {
    let dir = temp_dir("apk");
    let apk_path = dir.join("sample.apk");
    write_sample_apk(&apk_path);

    let info = applook_core::inspect_path(&apk_path).unwrap();
    assert_eq!(info.kind, PackageKind::Apk);
    assert_eq!(info.app_name.as_deref(), Some("AppLook Demo"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.applook.demo"));
    assert_eq!(info.version_name.as_deref(), Some("2.4.1"));
    assert_eq!(info.version_code.as_deref(), Some("241"));
    assert_eq!(info.min_os.as_deref(), Some("Android 8.0 Oreo (API 26)"));
    assert_eq!(info.target_os.as_deref(), Some("Android 15 (API 35)"));
    assert_eq!(info.launch_activity.as_deref(), Some(".MainActivity"));
    assert_eq!(info.architectures, vec!["arm64-v8a"]);
    assert_eq!(info.permissions, vec!["android.permission.INTERNET"]);
    assert_eq!(info.debuggable, Some(true));
    assert!(info.icon_png_base64.is_some());

    // 测试 APKM 分包容器（内嵌 base.apk + split_config.x86_64.apk）
    let apkm_path = dir.join("bundle.apkm");
    {
        let apk_bytes = fs::read(&apk_path).unwrap();
        let mut zip = ZipWriter::new(File::create(&apkm_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("info.json", opts).unwrap();
        zip.write_all(br#"{"pname":"com.example.applook.demo","app_name":"AppLook Split"}"#).unwrap();
        zip.start_file("base.apk", opts).unwrap();
        zip.write_all(&apk_bytes).unwrap();
        zip.start_file("split_config.x86_64.apk", opts).unwrap();
        zip.write_all(b"stub").unwrap();
        zip.finish().unwrap();
    }
    let apkm = applook_core::inspect_path(&apkm_path).unwrap();
    assert_eq!(apkm.kind, PackageKind::Apkm);
    assert_eq!(apkm.app_name.as_deref(), Some("AppLook Split"));
    assert_eq!(apkm.split_apks.len(), 2);
    assert!(apkm.architectures.contains(&"arm64-v8a".to_string()));
    assert!(apkm.architectures.contains(&"x86-64".to_string()));

    // 验证 C FFI 调用与释放
    unsafe {
        let cpath = CString::new(apk_path.to_str().unwrap()).unwrap();
        assert_eq!(applook_core::ffi::applook_is_supported_path(cpath.as_ptr()), 1);

        let html_ptr = applook_core::ffi::applook_render_html(cpath.as_ptr(), std::ptr::null());
        assert!(!html_ptr.is_null());
        let html = CStr::from_ptr(html_ptr).to_str().unwrap();
        assert!(html.contains("AppLook Demo"));
        assert!(html.contains("com.example.applook.demo"));
        applook_core::ffi::applook_free_string(html_ptr);

        let mut icon_len = 0usize;
        let icon_ptr = applook_core::ffi::applook_extract_icon_png(cpath.as_ptr(), 128, &mut icon_len);
        assert!(!icon_ptr.is_null() && icon_len > 32);
        applook_core::ffi::applook_free_bytes(icon_ptr, icon_len);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_aab_protobuf_parsing() {
    let dir = temp_dir("aab");
    let aab_path = dir.join("release.aab");
    {
        let mut zip = ZipWriter::new(File::create(&aab_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("base/manifest/AndroidManifest.xml", opts).unwrap();
        zip.write_all(&build_sample_aab_manifest_pb()).unwrap();
        zip.start_file("base/resources.pb", opts).unwrap();
        zip.write_all(&build_sample_aab_resources_pb()).unwrap();
        zip.start_file("base/res/mipmap-xxxhdpi/ic_launcher.png", opts).unwrap();
        zip.write_all(&make_standard_png(12, 120, 220)).unwrap();
        zip.start_file("base/lib/arm64-v8a/libcore.so", opts).unwrap();
        zip.write_all(b"\x7fELF").unwrap();
        zip.start_file("feature_pay/manifest/AndroidManifest.xml", opts).unwrap();
        zip.write_all(&[]).unwrap();
        zip.finish().unwrap();
    }

    let info = applook_core::inspect_path(&aab_path).unwrap();
    assert_eq!(info.kind, PackageKind::Aab);
    assert_eq!(info.app_name.as_deref(), Some("BundleApp"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.bundle"));
    assert_eq!(info.version_name.as_deref(), Some("3.0.0"));
    assert_eq!(info.version_code.as_deref(), Some("300"));
    assert_eq!(info.min_os.as_deref(), Some("Android 7.0 Nougat (API 24)"));
    assert_eq!(info.permissions, vec!["android.permission.CAMERA"]);
    assert_eq!(info.split_modules, vec!["base", "feature_pay"]);
    assert!(info.icon_png_base64.is_some());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ipa_cgbi_icon_and_mobileprovision() {
    let dir = temp_dir("ipa");
    let ipa_path = dir.join("demo.ipa");
    {
        let mut zip = ZipWriter::new(File::create(&ipa_path).unwrap());
        let opts = SimpleFileOptions::default();

        let info_plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleDisplayName</key><string>My iOS App</string>
  <key>CFBundleIdentifier</key><string>com.example.myios</string>
  <key>CFBundleShortVersionString</key><string>1.8.0</string>
  <key>CFBundleVersion</key><string>88</string>
  <key>MinimumOSVersion</key><string>15.0</string>
  <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
  <key>CFBundleIcons</key><dict>
    <key>CFBundlePrimaryIcon</key><dict>
      <key>CFBundleIconFiles</key><array><string>AppIcon60x60</string></array>
    </dict>
  </dict>
  <key>NSAppTransportSecurity</key><dict>
    <key>NSAllowsArbitraryLoads</key><true/>
  </dict>
</dict></plist>"#;
        zip.start_file("Payload/Demo.app/Info.plist", opts).unwrap();
        zip.write_all(info_plist.as_bytes()).unwrap();

        // 写入苹果魔改 CgBI PNG 图标，验证能自动还原为标准 PNG
        zip.start_file("Payload/Demo.app/AppIcon60x60@3x.png", opts).unwrap();
        zip.write_all(&make_cgbi_png(240, 80, 30, 200)).unwrap();

        // 模拟 CMS 二进制前缀包裹的 embedded.mobileprovision
        let mut prov = vec![0x30, 0x82, 0x01, 0x00];
        prov.extend_from_slice(
            br#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>Name</key><string>AdHoc Profile</string>
  <key>UUID</key><string>11111111-2222-3333-4444-555555555555</string>
  <key>TeamName</key><string>Example Tech Co.</string>
  <key>TeamIdentifier</key><array><string>ABCDE12345</string></array>
  <key>Platform</key><array><string>iOS</string></array>
  <key>ProvisionedDevices</key><array><string>00008110-0011223344556677</string></array>
  <key>Entitlements</key><dict>
    <key>application-identifier</key><string>ABCDE12345.com.example.myios</string>
    <key>get-task-allow</key><false/>
  </dict>
</dict></plist>"#,
        );
        prov.extend_from_slice(&[0x00, 0x01, 0x02]);
        zip.start_file("Payload/Demo.app/embedded.mobileprovision", opts)
            .unwrap();
        zip.write_all(&prov).unwrap();
        zip.finish().unwrap();
    }

    let info = applook_core::inspect_path(&ipa_path).unwrap();
    assert_eq!(info.kind, PackageKind::Ipa);
    assert_eq!(info.app_name.as_deref(), Some("My iOS App"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.myios"));
    assert_eq!(info.min_os.as_deref(), Some("iOS 15.0"));
    assert_eq!(info.device_families, vec!["iPhone", "iPad"]);
    assert_eq!(info.transport_security.len(), 1);
    assert!(info.entitlements.iter().any(|kv| kv.key == "application-identifier"));
    let prov = info.provisioning.as_ref().unwrap();
    assert_eq!(prov.profile_type.as_deref(), Some("Ad-Hoc"));
    assert_eq!(prov.team_name.as_deref(), Some("Example Tech Co."));
    assert_eq!(prov.provisioned_devices.len(), 1);

    // 验证 CgBI PNG 被准确解码并恢复为标准 RGBA 像素颜色
    let decoded_png = info.icon_png_bytes.as_ref().unwrap();
    assert!(decoded_png.starts_with(b"\x89PNG\r\n\x1a\n"));
    assert!(!applook_core::icon::is_cgbi_png(decoded_png));
    let img = image::load_from_memory(decoded_png).unwrap().to_rgba8();
    let px = img.get_pixel(0, 0);
    assert!((px[0] as i32 - 240).abs() <= 2);
    assert!((px[1] as i32 - 80).abs() <= 2);
    assert!((px[2] as i32 - 30).abs() <= 2);
    assert_eq!(px[3], 200);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_hap_msix_nupkg() {
    let dir = temp_dir("others");

    // 1. HarmonyOS .hap
    let hap_path = dir.join("entry.hap");
    {
        let mut zip = ZipWriter::new(File::create(&hap_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("module.json", opts).unwrap();
        zip.write_all(
            br#"{
              "app": {"bundleName":"com.example.harmony","versionName":"1.2.0","versionCode":102,"vendor":"HarmonyDev","minAPIVersion":12},
              "module": {"name":"entry","type":"entry","deviceTypes":["phone","tablet"],"requestPermissions":[{"name":"ohos.permission.INTERNET"}]}
            }"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    let hap = applook_core::inspect_path(&hap_path).unwrap();
    assert_eq!(hap.kind, PackageKind::Hap);
    assert_eq!(hap.package_id.as_deref(), Some("com.example.harmony"));
    assert_eq!(hap.min_os.as_deref(), Some("HarmonyOS API 12"));

    // 2. Windows .msix
    let msix_path = dir.join("app.msix");
    {
        let mut zip = ZipWriter::new(File::create(&msix_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("AppxManifest.xml", opts).unwrap();
        zip.write_all(
            br#"<?xml version="1.0" encoding="utf-8"?>
            <Package>
              <Identity Name="Example.WinApp" Publisher="CN=Example" Version="4.0.1.0" ProcessorArchitecture="x64"/>
              <Properties><DisplayName>WinApp</DisplayName><PublisherDisplayName>Example Corp</PublisherDisplayName></Properties>
              <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0"/></Dependencies>
              <Capabilities><Capability Name="internetClient"/></Capabilities>
            </Package>"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    let msix = applook_core::inspect_path(&msix_path).unwrap();
    assert_eq!(msix.kind, PackageKind::Msix);
    assert_eq!(msix.app_name.as_deref(), Some("WinApp"));
    assert_eq!(msix.architectures, vec!["x64"]);
    assert_eq!(msix.permissions, vec!["internetClient"]);

    // 3. NuGet .nupkg
    let nupkg_path = dir.join("demo.1.0.0.nupkg");
    {
        let mut zip = ZipWriter::new(File::create(&nupkg_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("Demo.Pkg.nuspec", opts).unwrap();
        zip.write_all(
            br#"<?xml version="1.0"?><package><metadata><id>Demo.Pkg</id><version>1.0.0</version><authors>Tester</authors><description>Sample NuGet</description></metadata></package>"#,
        )
        .unwrap();
        zip.finish().unwrap();
    }
    let nu = applook_core::inspect_path(&nupkg_path).unwrap();
    assert_eq!(nu.kind, PackageKind::Nupkg);
    assert_eq!(nu.package_id.as_deref(), Some("Demo.Pkg"));

    let _ = fs::remove_dir_all(&dir);
}
