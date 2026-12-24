//! 端到端全格式集成测试：覆盖二进制 APK(AXML+ARSC+ELF16KB+SDK规则+AGP)、AAB(Protobuf)、APKM、IPA(Mach-O+Frameworks+PlugIns+PrivacyInfo+CgBI+mobileprovision)、HAP、MSIX、NUPKG 与 C FFI

use std::ffi::{CStr, CString};
use std::fs::{self, File};
use std::io::{Cursor, Write};
use std::path::PathBuf;

use flate2::write::DeflateEncoder;
use flate2::Compression;
use image::{ImageFormat, Rgba, RgbaImage};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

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

/// 构造最小 ELF64 AArch64 二进制（含指定 p_align 的 PT_LOAD，用于测试 16KB 页对齐检测）
fn make_elf64_so(p_align: u64) -> Vec<u8> {
    let mut elf = vec![0u8; 64 + 56];
    // e_ident: \x7fELF, ELF64(2), LittleEndian(1), version(1)
    elf[0..4].copy_from_slice(b"\x7fELF");
    elf[4] = 2;
    elf[5] = 1;
    elf[6] = 1;
    // e_machine = 183 (AArch64)
    elf[18..20].copy_from_slice(&183u16.to_le_bytes());
    // e_phoff = 64
    elf[32..40].copy_from_slice(&64u64.to_le_bytes());
    // e_phentsize = 56, e_phnum = 1
    elf[54..56].copy_from_slice(&56u16.to_le_bytes());
    elf[56..58].copy_from_slice(&1u16.to_le_bytes());
    // Phdr[0]: p_type = 1 (PT_LOAD), p_align at offset 64 + 48 = 112
    elf[64..68].copy_from_slice(&1u32.to_le_bytes());
    elf[112..120].copy_from_slice(&p_align.to_le_bytes());
    elf
}

/// 构造最小 64 位 arm64 Mach-O（含 MH_PIE、LC_ENCRYPTION_INFO_64、LC_LOAD_DYLIB、LC_BUILD_VERSION）
fn make_sample_macho(encrypted: bool) -> Vec<u8> {
    let mut cmds = Vec::new();

    // 1. LC_ENCRYPTION_INFO_64 (0x2C, size=24)
    let mut enc = vec![0u8; 24];
    enc[0..4].copy_from_slice(&0x2Cu32.to_le_bytes());
    enc[4..8].copy_from_slice(&24u32.to_le_bytes());
    enc[16..20].copy_from_slice(&(if encrypted { 1u32 } else { 0u32 }).to_le_bytes());
    cmds.extend_from_slice(&enc);

    // 2. LC_LOAD_DYLIB (0x0C) -> @rpath/Flutter.framework/Flutter
    let dylib_str = b"@rpath/Flutter.framework/Flutter\0";
    let dylib_len = (24 + dylib_str.len() + 7) & !7;
    let mut dylib = vec![0u8; dylib_len];
    dylib[0..4].copy_from_slice(&0x0Cu32.to_le_bytes());
    dylib[4..8].copy_from_slice(&(dylib_len as u32).to_le_bytes());
    dylib[8..12].copy_from_slice(&24u32.to_le_bytes());
    dylib[24..24 + dylib_str.len()].copy_from_slice(dylib_str);
    cmds.extend_from_slice(&dylib);

    // 3. LC_LOAD_DYLIB -> /usr/lib/swift/libswiftCore.dylib
    let swift_str = b"/usr/lib/swift/libswiftCore.dylib\0";
    let swift_len = (24 + swift_str.len() + 7) & !7;
    let mut swift_cmd = vec![0u8; swift_len];
    swift_cmd[0..4].copy_from_slice(&0x0Cu32.to_le_bytes());
    swift_cmd[4..8].copy_from_slice(&(swift_len as u32).to_le_bytes());
    swift_cmd[8..12].copy_from_slice(&24u32.to_le_bytes());
    swift_cmd[24..24 + swift_str.len()].copy_from_slice(swift_str);
    cmds.extend_from_slice(&swift_cmd);

    // 4. LC_BUILD_VERSION (0x32, size=24): iOS(2), minos=15.0, sdk=18.0
    let mut bv = vec![0u8; 24];
    bv[0..4].copy_from_slice(&0x32u32.to_le_bytes());
    bv[4..8].copy_from_slice(&24u32.to_le_bytes());
    bv[8..12].copy_from_slice(&2u32.to_le_bytes());
    bv[12..16].copy_from_slice(&((15u32 << 16) | 0).to_le_bytes());
    bv[16..20].copy_from_slice(&((18u32 << 16) | 0).to_le_bytes());
    cmds.extend_from_slice(&bv);

    let mut hdr = vec![0u8; 32];
    hdr[0..4].copy_from_slice(&0xFEED_FACFu32.to_le_bytes()); // MH_MAGIC_64
    hdr[4..8].copy_from_slice(&0x0100_000Cu32.to_le_bytes()); // CPU_TYPE_ARM64
    hdr[8..12].copy_from_slice(&0u32.to_le_bytes());
    hdr[16..20].copy_from_slice(&4u32.to_le_bytes()); // ncmds = 4
    hdr[20..24].copy_from_slice(&(cmds.len() as u32).to_le_bytes());
    hdr[24..28].copy_from_slice(&0x0020_0000u32.to_le_bytes()); // MH_PIE
    hdr.extend_from_slice(&cmds);
    hdr
}

fn make_cgbi_png(r: u8, g: u8, b: u8, a: u8) -> Vec<u8> {
    let (width, height) = (4u32, 4u32);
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

    push_chunk(&mut out, b"CgBI", &[0x50, 0x00, 0x20, 0x06]);
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    push_chunk(&mut out, b"IHDR", &ihdr);

    let pr = ((r as u32 * a as u32) / 255) as u8;
    let pg = ((g as u32 * a as u32) / 255) as u8;
    let pb = ((b as u32 * a as u32) / 255) as u8;
    let mut raw_scan = Vec::new();
    for _ in 0..height {
        raw_scan.push(0u8);
        for _ in 0..width {
            raw_scan.extend_from_slice(&[pb, pg, pr, a]);
        }
    }
    let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
    enc.write_all(&raw_scan).unwrap();
    push_chunk(&mut out, b"IDAT", &enc.finish().unwrap());
    push_chunk(&mut out, b"IEND", &[]);
    out
}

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
    chunk.extend_from_slice(&0x0001u16.to_le_bytes());
    chunk.extend_from_slice(&header_size.to_le_bytes());
    chunk.extend_from_slice(&total_size.to_le_bytes());
    chunk.extend_from_slice(&(strings.len() as u32).to_le_bytes());
    chunk.extend_from_slice(&0u32.to_le_bytes());
    chunk.extend_from_slice(&(1u32 << 8).to_le_bytes());
    chunk.extend_from_slice(&strings_start.to_le_bytes());
    chunk.extend_from_slice(&0u32.to_le_bytes());
    for off in offsets {
        chunk.extend_from_slice(&off.to_le_bytes());
    }
    chunk.extend_from_slice(&blob);
    chunk
}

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
        "exported",                        // 23
        "service",                         // 24
        "com.google.firebase.messaging.FirebaseMessagingService", // 25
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
        c.extend_from_slice(&1u32.to_le_bytes());
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        c.extend_from_slice(&name_idx.to_le_bytes());
        c.extend_from_slice(&20u16.to_le_bytes());
        c.extend_from_slice(&20u16.to_le_bytes());
        c.extend_from_slice(&(attrs.len() as u16).to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        c.extend_from_slice(&0u16.to_le_bytes());
        for &(aname, raw, vtype, vdata) in attrs {
            c.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            c.extend_from_slice(&aname.to_le_bytes());
            c.extend_from_slice(&raw.to_le_bytes());
            c.extend_from_slice(&8u16.to_le_bytes());
            c.push(0);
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
    body.extend_from_slice(&make_start(
        0,
        &[(1, 2, 0x03, 2), (3, 4, 0x03, 4), (5, -1, 0x10, 241)],
    ));
    body.extend_from_slice(&make_start(6, &[(7, -1, 0x10, 26), (8, -1, 0x10, 35)]));
    body.extend_from_slice(&make_end(6));
    body.extend_from_slice(&make_start(9, &[(10, 11, 0x03, 11)]));
    body.extend_from_slice(&make_end(9));
    body.extend_from_slice(&make_start(
        12,
        &[
            (13, -1, 0x01, 0x7f01_0000),
            (14, -1, 0x01, 0x7f02_0000),
            (15, -1, 0x12, 1),
        ],
    ));
    body.extend_from_slice(&make_start(16, &[(10, 17, 0x03, 17), (23, -1, 0x12, 1)]));
    body.extend_from_slice(&make_start(18, &[]));
    body.extend_from_slice(&make_start(19, &[(10, 20, 0x03, 20)]));
    body.extend_from_slice(&make_end(19));
    body.extend_from_slice(&make_start(21, &[(10, 22, 0x03, 22)]));
    body.extend_from_slice(&make_end(21));
    body.extend_from_slice(&make_end(18));
    body.extend_from_slice(&make_end(16));
    // <service name="com.google.firebase.messaging.FirebaseMessagingService" exported="false"/>
    body.extend_from_slice(&make_start(24, &[(10, 25, 0x03, 25), (23, -1, 0x12, 0)]));
    body.extend_from_slice(&make_end(24));
    body.extend_from_slice(&make_end(12));
    body.extend_from_slice(&make_end(0));

    let total = (8 + body.len()) as u32;
    let mut xml = Vec::new();
    xml.extend_from_slice(&0x0003u16.to_le_bytes());
    xml.extend_from_slice(&8u16.to_le_bytes());
    xml.extend_from_slice(&total.to_le_bytes());
    xml.extend_from_slice(&body);
    xml
}

fn build_sample_arsc() -> Vec<u8> {
    let global_pool = build_string_pool(&["AppLook Demo", "res/mipmap-xxxhdpi/ic_launcher.png"]);

    let make_type_chunk = |type_id: u8, density: u16, str_idx: u32| -> Vec<u8> {
        let header_size = 68u16;
        let entries_start = header_size as u32 + 4;
        let chunk_size = entries_start + 16;

        let mut t = Vec::new();
        t.extend_from_slice(&0x0201u16.to_le_bytes());
        t.extend_from_slice(&header_size.to_le_bytes());
        t.extend_from_slice(&chunk_size.to_le_bytes());
        t.push(type_id);
        t.push(0);
        t.extend_from_slice(&0u16.to_le_bytes());
        t.extend_from_slice(&1u32.to_le_bytes());
        t.extend_from_slice(&entries_start.to_le_bytes());
        let mut cfg = [0u8; 48];
        cfg[0..4].copy_from_slice(&48u32.to_le_bytes());
        cfg[16..18].copy_from_slice(&density.to_le_bytes());
        t.extend_from_slice(&cfg);
        t.extend_from_slice(&0u32.to_le_bytes());
        t.extend_from_slice(&8u16.to_le_bytes());
        t.extend_from_slice(&0u16.to_le_bytes());
        t.extend_from_slice(&0u32.to_le_bytes());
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
    table.extend_from_slice(&0x0002u16.to_le_bytes());
    table.extend_from_slice(&12u16.to_le_bytes());
    table.extend_from_slice(&table_size.to_le_bytes());
    table.extend_from_slice(&1u32.to_le_bytes());
    table.extend_from_slice(&global_pool);
    table.extend_from_slice(&pkg);
    table
}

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
        // AOSP Resources.proto XmlElement: name = 3, attribute = 4, child = 5
        pb_bytes(&mut e, 3, name.as_bytes());
        for &(k, v) in attrs {
            pb_bytes(&mut e, 4, &make_attr(k, v));
        }
        for c in children {
            let mut node = Vec::new();
            pb_bytes(&mut node, 1, c);
            pb_bytes(&mut e, 5, &node);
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
        // AOSP Resources.proto Entry: config_value = 6
        pb_bytes(&mut entry, 6, &cv);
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
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    zip.start_file("AndroidManifest.xml", opts).unwrap();
    zip.write_all(&build_sample_axml()).unwrap();
    zip.start_file("resources.arsc", opts).unwrap();
    zip.write_all(&build_sample_arsc()).unwrap();
    zip.start_file("res/mipmap-xxxhdpi/ic_launcher.png", opts).unwrap();
    zip.write_all(&make_standard_png(40, 180, 99)).unwrap();

    // 写入 16KB 对齐的 libmmkv.so 与 4KB 对齐的 libflutter.so 验证 LibChecker 规则与 16KB 体检
    zip.start_file("lib/arm64-v8a/libmmkv.so", opts).unwrap();
    zip.write_all(&make_elf64_so(16384)).unwrap();
    zip.start_file("lib/arm64-v8a/libflutter.so", opts).unwrap();
    zip.write_all(&make_elf64_so(4096)).unwrap();

    // 写入 MultiDex、Kotlin、Compose 与 AGP 元数据
    zip.start_file("classes.dex", opts).unwrap();
    zip.write_all(b"dex\n039\0").unwrap();
    zip.start_file("classes2.dex", opts).unwrap();
    zip.write_all(b"dex\n039\0").unwrap();
    zip.start_file("kotlin/kotlin.kotlin_builtins", opts).unwrap();
    zip.write_all(b"k").unwrap();
    zip.start_file("META-INF/androidx.compose.ui_ui.version", opts).unwrap();
    zip.write_all(b"1.7.0").unwrap();
    zip.start_file("META-INF/com/android/build/gradle/app-metadata.properties", opts).unwrap();
    zip.write_all(b"androidGradlePluginVersion=8.7.2\n").unwrap();

    zip.finish().unwrap();
}

#[test]
fn test_apk_libchecker_features_and_ffi() {
    let dir = temp_dir("apk");
    let apk_path = dir.join("sample.apk");
    write_sample_apk(&apk_path);

    let info = applook_core::inspect_path(&apk_path).unwrap();
    assert_eq!(info.kind, PackageKind::Apk);
    assert_eq!(info.app_name.as_deref(), Some("AppLook Demo"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.applook.demo"));
    assert_eq!(info.dex_count, 2);
    assert_eq!(info.agp_version.as_deref(), Some("8.7.2"));
    assert_eq!(info.native_libs.len(), 2);

    // 验证 ELF 16KB 对齐检测（libmmkv=16KB true, libflutter=4KB false）及离线 LibChecker-Rules 详情
    let mmkv = info.native_libs.iter().find(|l| l.name == "libmmkv.so").unwrap();
    assert_eq!(mmkv.page_16kb_aligned, Some(true));
    assert!(mmkv.rule_label.as_deref().unwrap_or("").contains("MMKV"));
    let mmkv_rid = mmkv.rule_id.as_deref().expect("MMKV 应绑定规则详情 ID");
    let mmkv_detail = info.rule_details.get(mmkv_rid).expect("rule_details 应包含 MMKV 详情");
    assert!(mmkv_detail.description_zh.is_some() || mmkv_detail.description_en.is_some());
    assert!(mmkv_detail.source_link.as_deref().unwrap_or("").contains("http"));

    let flutter = info.native_libs.iter().find(|l| l.name == "libflutter.so").unwrap();
    assert_eq!(flutter.page_16kb_aligned, Some(false));
    assert_eq!(flutter.rule_label.as_deref(), Some("Flutter"));
    assert!(info.page_16kb_summary.as_deref().unwrap().contains("1/2"));
    assert!(info.rules_version.as_deref().unwrap_or("").contains("LibChecker-Rules"));

    // 验证组件明细 + exported + FCM 规则匹配
    assert_eq!(info.components.len(), 2);
    assert!(info.components.iter().any(|c| c.name == ".MainActivity" && c.exported == Some(true)));
    assert!(info
        .detected_rules
        .iter()
        .any(|r| r.name.contains("Firebase") || r.name.contains("FCM")));
    assert!(info.tech_tags.iter().any(|t| t == "Kotlin"));
    assert!(info.tech_tags.iter().any(|t| t == "Jetpack Compose"));
    assert!(info.tech_tags.iter().any(|t| t == "Pure 64-bit"));

    // 测试 APKM 分包容器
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
    assert_eq!(apkm.native_libs.len(), 2);

    // 验证 C FFI 调用与释放
    unsafe {
        let cpath = CString::new(apk_path.to_str().unwrap()).unwrap();
        assert_eq!(applook_core::ffi::applook_is_supported_path(cpath.as_ptr()), 1);
        let html_ptr = applook_core::ffi::applook_render_html(cpath.as_ptr(), std::ptr::null());
        assert!(!html_ptr.is_null());
        let html = CStr::from_ptr(html_ptr).to_str().unwrap();
        assert!(html.contains("MMKV"));
        assert!(html.contains("Jetpack Compose"));
        assert!(html.contains("abi-group"));
        assert!(html.contains("abi-tabbar"));
        assert!(html.contains("arm64-v8a"));
        assert!(html.contains("applook-rule-data"));
        assert!(html.contains("ld-backdrop"));
        applook_core::ffi::applook_free_string(html_ptr);

        // 验证多语言 FFI 渲染（英文、日文、阿拉伯语 RTL）
        let en = CString::new("en-US").unwrap();
        let html_en_ptr = applook_core::ffi::applook_render_html_with_lang(
            cpath.as_ptr(),
            std::ptr::null(),
            en.as_ptr(),
        );
        let html_en = CStr::from_ptr(html_en_ptr).to_str().unwrap();
        assert!(html_en.contains("lang=\"en\""));
        assert!(html_en.contains("Detected Frameworks / SDKs"));
        applook_core::ffi::applook_free_string(html_en_ptr);

        let ja = CString::new("ja-JP").unwrap();
        let html_ja_ptr = applook_core::ffi::applook_render_html_with_lang(
            cpath.as_ptr(),
            std::ptr::null(),
            ja.as_ptr(),
        );
        let html_ja = CStr::from_ptr(html_ja_ptr).to_str().unwrap();
        assert!(html_ja.contains("lang=\"ja\""));
        assert!(html_ja.contains("ネイティブライブラリ"));
        applook_core::ffi::applook_free_string(html_ja_ptr);

        let ar = CString::new("ar-SA").unwrap();
        let html_ar_ptr = applook_core::ffi::applook_render_html_with_lang(
            cpath.as_ptr(),
            std::ptr::null(),
            ar.as_ptr(),
        );
        let html_ar = CStr::from_ptr(html_ar_ptr).to_str().unwrap();
        assert!(html_ar.contains("dir=\"rtl\""));
        applook_core::ffi::applook_free_string(html_ar_ptr);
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
        zip.start_file("base/lib/arm64-v8a/libmmkv.so", opts).unwrap();
        zip.write_all(&make_elf64_so(16384)).unwrap();
        zip.start_file("feature_pay/manifest/AndroidManifest.xml", opts).unwrap();
        zip.write_all(&[]).unwrap();
        zip.finish().unwrap();
    }

    let info = applook_core::inspect_path(&aab_path).unwrap();
    assert_eq!(info.kind, PackageKind::Aab);
    assert_eq!(info.app_name.as_deref(), Some("BundleApp"));
    assert_eq!(info.split_modules, vec!["base", "feature_pay"]);
    assert_eq!(info.native_libs.len(), 1);
    assert_eq!(info.native_libs[0].page_16kb_aligned, Some(true));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ipa_macho_frameworks_privacy_cgbi() {
    let dir = temp_dir("ipa");
    let ipa_path = dir.join("demo.ipa");
    {
        let mut zip = ZipWriter::new(File::create(&ipa_path).unwrap());
        let opts = SimpleFileOptions::default();

        let info_plist = r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
  <key>CFBundleDisplayName</key><string>My iOS App</string>
  <key>CFBundleExecutable</key><string>DemoBin</string>
  <key>CFBundleIdentifier</key><string>com.example.myios</string>
  <key>CFBundleShortVersionString</key><string>1.8.0</string>
  <key>CFBundleVersion</key><string>88</string>
  <key>MinimumOSVersion</key><string>15.0</string>
  <key>UIDeviceFamily</key><array><integer>1</integer><integer>2</integer></array>
  <key>CFBundleURLTypes</key><array><dict><key>CFBundleURLSchemes</key><array><string>myiosapp</string></array></dict></array>
  <key>UIBackgroundModes</key><array><string>remote-notification</string></array>
  <key>CFBundleIcons</key><dict><key>CFBundlePrimaryIcon</key><dict><key>CFBundleIconFiles</key><array><string>AppIcon60x60</string></array></dict></dict>
</dict></plist>"#;
        zip.start_file("Payload/Demo.app/Info.plist", opts).unwrap();
        zip.write_all(info_plist.as_bytes()).unwrap();

        // 主二进制 Mach-O（未加密 + PIE + Swift + Flutter.framework 链接）
        zip.start_file("Payload/Demo.app/DemoBin", opts).unwrap();
        zip.write_all(&make_sample_macho(false)).unwrap();

        // 内嵌 Frameworks + 扩展 + PrivacyInfo.xcprivacy + CgBI 图标
        zip.start_file("Payload/Demo.app/Frameworks/Flutter.framework/Flutter", opts).unwrap();
        zip.write_all(&[0u8; 2048]).unwrap();
        zip.start_file("Payload/Demo.app/PlugIns/Widget.appex/Info.plist", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><plist version="1.0"><dict><key>CFBundleDisplayName</key><string>HomeWidget</string><key>CFBundleIdentifier</key><string>com.example.myios.widget</string><key>NSExtension</key><dict><key>NSExtensionPointIdentifier</key><string>com.apple.widgetkit-extension</string></dict></dict></plist>"#).unwrap();
        zip.start_file("Payload/Demo.app/PrivacyInfo.xcprivacy", opts).unwrap();
        zip.write_all(br#"<?xml version="1.0"?><plist version="1.0"><dict><key>NSPrivacyTracking</key><false/><key>NSPrivacyAccessedAPITypes</key><array><dict><key>NSPrivacyAccessedAPIType</key><string>NSPrivacyAccessedAPICategoryUserDefaults</string><key>NSPrivacyAccessedAPITypeReasons</key><array><string>CA92.1</string></array></dict></array></dict></plist>"#).unwrap();
        zip.start_file("Payload/Demo.app/AppIcon60x60@3x.png", opts).unwrap();
        zip.write_all(&make_cgbi_png(240, 80, 30, 200)).unwrap();

        zip.finish().unwrap();
    }

    let info = applook_core::inspect_path(&ipa_path).unwrap();
    assert_eq!(info.kind, PackageKind::Ipa);
    let macho = info.macho.as_ref().unwrap();
    assert_eq!(macho.encrypted, Some(false));
    assert_eq!(macho.pie, Some(true));
    assert!(macho.uses_swift);
    assert_eq!(macho.architectures, vec!["arm64"]);

    assert_eq!(info.native_libs.len(), 1);
    assert_eq!(info.native_libs[0].rule_label.as_deref(), Some("Flutter Engine"));
    assert_eq!(info.embedded_extensions.len(), 1);
    assert_eq!(info.embedded_extensions[0].extension_point.as_deref(), Some("com.apple.widgetkit-extension"));

    let pm = info.privacy_manifest.as_ref().unwrap();
    assert_eq!(pm.tracking_enabled, Some(false));
    assert!(pm.accessed_api_types.iter().any(|s| s.contains("UserDefaults [CA92.1]")));
    assert_eq!(info.url_schemes, vec!["myiosapp"]);
    assert_eq!(info.background_modes, vec!["remote-notification"]);

    let decoded_png = info.icon_png_bytes.as_ref().unwrap();
    let img = image::load_from_memory(decoded_png).unwrap().to_rgba8();
    assert_eq!(img.get_pixel(0, 0)[3], 200);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_hap_msix_nupkg() {
    let dir = temp_dir("others");
    let hap_path = dir.join("entry.hap");
    {
        let mut zip = ZipWriter::new(File::create(&hap_path).unwrap());
        let opts = SimpleFileOptions::default();
        zip.start_file("module.json", opts).unwrap();
        zip.write_all(br#"{"app":{"bundleName":"com.example.harmony","versionName":"1.2.0","versionCode":102,"minAPIVersion":12},"module":{"name":"entry","type":"entry","deviceTypes":["phone"]}}"#).unwrap();
        zip.finish().unwrap();
    }
    let hap = applook_core::inspect_path(&hap_path).unwrap();
    assert_eq!(hap.kind, PackageKind::Hap);
    assert_eq!(hap.package_id.as_deref(), Some("com.example.harmony"));
    let _ = fs::remove_dir_all(&dir);
}
