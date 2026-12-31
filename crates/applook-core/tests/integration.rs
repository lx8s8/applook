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
    bv[12..16].copy_from_slice(&(15u32 << 16).to_le_bytes());
    bv[16..20].copy_from_slice(&(18u32 << 16).to_le_bytes());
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
    let mut line = Vec::with_capacity(1 + (width as usize) * 4);
    line.push(0u8);
    let px = [pb, pg, pr, a];
    for _ in 0..width {
        line.extend_from_slice(&px);
    }
    let mut raw_scan = Vec::with_capacity((height as usize) * line.len());
    for _ in 0..height {
        raw_scan.extend_from_slice(&line);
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
    pb_varint(out, (field as u64) << 3);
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

fn write_tar_entry(out: &mut Vec<u8>, name: &str, data: &[u8]) {
    let mut hdr = [0u8; 512];
    let nb = name.as_bytes();
    hdr[..nb.len().min(100)].copy_from_slice(&nb[..nb.len().min(100)]);
    hdr[100..108].copy_from_slice(b"0000644\0");
    hdr[108..116].copy_from_slice(b"0000000\0");
    hdr[116..124].copy_from_slice(b"0000000\0");
    let sz_oct = format!("{:011o}\0", data.len());
    hdr[124..136].copy_from_slice(sz_oct.as_bytes());
    hdr[136..148].copy_from_slice(b"00000000000\0");
    hdr[148..156].copy_from_slice(b"        ");
    hdr[156] = b'0';
    hdr[257..263].copy_from_slice(b"ustar\0");
    hdr[263..265].copy_from_slice(b"00");
    let cksum: u32 = hdr.iter().map(|&b| b as u32).sum();
    let ck_oct = format!("{:06o}\0 ", cksum);
    hdr[148..156].copy_from_slice(ck_oct.as_bytes());
    out.extend_from_slice(&hdr);
    out.extend_from_slice(data);
    let pad = (512 - (data.len() % 512)) % 512;
    out.resize(out.len() + pad, 0);
}

fn write_ar_member(out: &mut Vec<u8>, name: &str, data: &[u8]) {
    let hdr = format!(
        "{:<16}{:<12}{:<6}{:<6}{:<8}{:<10}`\n",
        name, "0", "0", "0", "100644", data.len()
    );
    assert_eq!(hdr.len(), 60);
    out.extend_from_slice(hdr.as_bytes());
    out.extend_from_slice(data);
    if data.len() % 2 == 1 {
        out.push(b'\n');
    }
}

#[test]
fn test_aar_inspection_and_permissions() {
    let dir = temp_dir("aar");
    let aar_path = dir.join("sdk-core-1.0.aar");
    {
        let mut jar_buf = Cursor::new(Vec::new());
        {
            let mut jz = ZipWriter::new(&mut jar_buf);
            let opts = SimpleFileOptions::default();
            jz.start_file("com/example/sdk/Client.class", opts).unwrap();
            jz.write_all(&[0xCA, 0xFE, 0xBA, 0xBE]).unwrap();
            jz.start_file("META-INF/sdk.kotlin_module", opts).unwrap();
            jz.write_all(&[1, 2, 3]).unwrap();
            jz.finish().unwrap();
        }

        let mut zip = ZipWriter::new(File::create(&aar_path).unwrap());
        let opts = SimpleFileOptions::default();
        let manifest = r#"<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.example.sdk">
  <uses-sdk android:minSdkVersion="23" android:targetSdkVersion="35"/>
  <uses-permission android:name="android.permission.CAMERA"/>
  <uses-permission android:name="android.permission.ACCESS_FINE_LOCATION"/>
  <uses-permission android:name="android.permission.INTERNET"/>
</manifest>"#;
        zip.start_file("AndroidManifest.xml", opts).unwrap();
        zip.write_all(manifest.as_bytes()).unwrap();
        zip.start_file("classes.jar", opts).unwrap();
        zip.write_all(jar_buf.get_ref()).unwrap();
        zip.start_file("jni/arm64-v8a/libmmkv.so", opts).unwrap();
        zip.write_all(&make_elf64_so(16384)).unwrap();
        zip.start_file("proguard.txt", opts).unwrap();
        zip.write_all(b"-keep class com.example.sdk.** { *; }\n").unwrap();
        zip.start_file("R.txt", opts).unwrap();
        zip.write_all(b"int string sdk_name 0x0\nint id root 0x0\n").unwrap();
        zip.start_file("prefab/modules/mmkv/module.json", opts).unwrap();
        zip.write_all(b"{}").unwrap();
        zip.finish().unwrap();
    }

    let info = applook_core::inspect_path(&aar_path).unwrap();
    assert_eq!(info.kind, PackageKind::Aar);
    assert_eq!(info.package_id.as_deref(), Some("com.example.sdk"));
    assert!(info.tech_tags.iter().any(|t| t == "Kotlin"));
    assert!(info.tech_tags.iter().any(|t| t == "ProGuard Rules"));
    assert!(info.tech_tags.iter().any(|t| t == "Prefab C/C++"));
    assert_eq!(info.native_libs.len(), 1);
    assert_eq!(info.native_libs[0].rule_label.as_deref(), Some("MMKV"));
    assert!(info.file_sha256.as_ref().is_some_and(|h| h.len() == 64));
    assert!(!info.size_breakdown.is_empty());
    // 权限风险分级：CAMERA -> high, ACCESS_FINE_LOCATION -> medium, INTERNET -> normal
    assert_eq!(info.permission_details.len(), 3);
    assert_eq!(info.permission_details[0].risk, "high");
    assert_eq!(info.permission_details[1].risk, "medium");
    assert_eq!(info.permission_details[2].risk, "normal");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_deb_ios_tweak_inspection() {
    use flate2::write::GzEncoder;

    let dir = temp_dir("deb");
    let deb_path = dir.join("demo_tweak.deb");

    let mut ctrl_tar = Vec::new();
    write_tar_entry(
        &mut ctrl_tar,
        "./control",
        b"Package: com.example.tweak\nName: DemoTweak\nVersion: 1.5.0\nArchitecture: iphoneos-arm64\nAuthor: Alice\nDepends: mobilesubstrate\nDescription: Sample Rootless iOS Tweak\n",
    );
    write_tar_entry(&mut ctrl_tar, "./postinst", b"#!/bin/sh\necho ok\n");
    ctrl_tar.resize(ctrl_tar.len() + 1024, 0);
    let mut ctrl_gz = GzEncoder::new(Vec::new(), Compression::default());
    ctrl_gz.write_all(&ctrl_tar).unwrap();
    let ctrl_gz = ctrl_gz.finish().unwrap();

    let mut data_tar = Vec::new();
    write_tar_entry(
        &mut data_tar,
        "./var/jb/Library/MobileSubstrate/DynamicLibraries/DemoTweak.dylib",
        &make_sample_macho(false),
    );
    write_tar_entry(
        &mut data_tar,
        "./var/jb/Library/MobileSubstrate/DynamicLibraries/DemoTweak.plist",
        br#"<?xml version="1.0"?><plist version="1.0"><dict><key>Filter</key><dict><key>Bundles</key><array><string>com.apple.springboard</string></array></dict></dict></plist>"#,
    );
    data_tar.resize(data_tar.len() + 1024, 0);
    let mut data_gz = GzEncoder::new(Vec::new(), Compression::default());
    data_gz.write_all(&data_tar).unwrap();
    let data_gz = data_gz.finish().unwrap();

    let mut deb = Vec::new();
    deb.extend_from_slice(b"!<arch>\n");
    write_ar_member(&mut deb, "debian-binary", b"2.0\n");
    write_ar_member(&mut deb, "control.tar.gz", &ctrl_gz);
    write_ar_member(&mut deb, "data.tar.gz", &data_gz);
    fs::write(&deb_path, &deb).unwrap();

    let info = applook_core::inspect_path(&deb_path).unwrap();
    assert_eq!(info.kind, PackageKind::Deb);
    assert_eq!(info.app_name.as_deref(), Some("DemoTweak"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.tweak"));
    assert!(info.tech_tags.iter().any(|t| t == "iOS Tweak"));
    assert!(info.tech_tags.iter().any(|t| t.contains("Rootless")));
    assert_eq!(info.native_libs.len(), 1);
    assert!(info
        .extra_fields
        .iter()
        .any(|kv| kv.key == "Hook Targets" && kv.value.contains("com.apple.springboard")));
    assert!(info.warnings.iter().any(|w| w.contains("postinst")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_pkg_xar_inspection() {
    use flate2::write::{GzEncoder, ZlibEncoder};

    let dir = temp_dir("pkg");
    let pkg_path = dir.join("installer.pkg");

    let dist_xml = br#"<?xml version="1.0" encoding="utf-8"?>
<installer-gui-script minSpecVersion="2">
  <title>Demo Mac Tool</title>
  <options hostArchitectures="arm64,x86_64"/>
  <os-version min="13.0"/>
  <pkg-ref id="com.example.mactool" version="3.1.0">#core.pkg</pkg-ref>
</installer-gui-script>"#;

    let pkginfo_xml = br#"<?xml version="1.0" encoding="utf-8"?>
<pkg-info identifier="com.example.mactool" version="3.1.0" install-location="/Applications" auth="root">
  <payload numberOfFiles="42" installKBytes="8192"/>
</pkg-info>"#;

    // 构造 gzip-cpio (070707) 脚本流，含 postinstall
    let mut cpio = Vec::new();
    let push_cpio = |dst: &mut Vec<u8>, name: &str, body: &[u8]| {
        let name_nul = format!("{name}\0");
        let hdr = format!(
            "07070700000000000010075500000000000000000100000000000000000{:06o}{:011o}",
            name_nul.len(),
            body.len()
        );
        assert_eq!(hdr.len(), 76);
        dst.extend_from_slice(hdr.as_bytes());
        dst.extend_from_slice(name_nul.as_bytes());
        dst.extend_from_slice(body);
    };
    push_cpio(&mut cpio, "./postinstall", b"#!/bin/sh\nexit 0\n");
    push_cpio(&mut cpio, "TRAILER!!!", b"");
    let mut scripts_gz = GzEncoder::new(Vec::new(), Compression::default());
    scripts_gz.write_all(&cpio).unwrap();
    let scripts_gz = scripts_gz.finish().unwrap();

    // 拼装 XAR heap 与 TOC XML
    let off_dist = 0usize;
    let off_info = dist_xml.len();
    let off_scripts = off_info + pkginfo_xml.len();
    let mut heap = Vec::new();
    heap.extend_from_slice(dist_xml);
    heap.extend_from_slice(pkginfo_xml);
    heap.extend_from_slice(&scripts_gz);

    let toc_xml = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<xar><toc>
  <file id="1"><name>Distribution</name><type>file</type><data><offset>{off_dist}</offset><length>{}</length><size>{}</size><encoding style="application/octet-stream"/></data></file>
  <file id="2"><name>PackageInfo</name><type>file</type><data><offset>{off_info}</offset><length>{}</length><size>{}</size><encoding style="application/octet-stream"/></data></file>
  <file id="3"><name>Scripts</name><type>file</type><data><offset>{off_scripts}</offset><length>{}</length><size>{}</size><encoding style="application/octet-stream"/></data></file>
</toc></xar>"#,
        dist_xml.len(),
        dist_xml.len(),
        pkginfo_xml.len(),
        pkginfo_xml.len(),
        scripts_gz.len(),
        scripts_gz.len(),
    );

    let mut toc_zlib = ZlibEncoder::new(Vec::new(), Compression::default());
    toc_zlib.write_all(toc_xml.as_bytes()).unwrap();
    let toc_comp = toc_zlib.finish().unwrap();

    let mut xar = Vec::new();
    xar.extend_from_slice(b"xar!");
    xar.extend_from_slice(&28u16.to_be_bytes());
    xar.extend_from_slice(&1u16.to_be_bytes());
    xar.extend_from_slice(&(toc_comp.len() as u64).to_be_bytes());
    xar.extend_from_slice(&(toc_xml.len() as u64).to_be_bytes());
    xar.extend_from_slice(&1u32.to_be_bytes());
    xar.extend_from_slice(&toc_comp);
    xar.extend_from_slice(&heap);
    fs::write(&pkg_path, &xar).unwrap();

    let info = applook_core::inspect_path(&pkg_path).unwrap();
    assert_eq!(info.kind, PackageKind::Pkg);
    assert_eq!(info.app_name.as_deref(), Some("Demo Mac Tool"));
    assert_eq!(info.package_id.as_deref(), Some("com.example.mactool"));
    assert_eq!(info.version_name.as_deref(), Some("3.1.0"));
    assert_eq!(info.min_os.as_deref(), Some("macOS 13.0"));
    assert!(info.tech_tags.iter().any(|t| t == "Install Scripts"));
    assert!(info.tech_tags.iter().any(|t| t == "Requires Root"));
    assert!(info.warnings.iter().any(|w| w.contains("postinstall")));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_adaptive_vector_icon_and_diff_markdown_ffi() {
    use applook_core::formats::android_vector::{
        composite_adaptive_icon, vector_xml_to_svg, IconLayer, VecXmlNode,
    };
    use std::collections::HashMap;

    // 1. 测试 VectorDrawable -> SVG -> Adaptive Icon 256x256 合成光栅化
    let mut root_attrs = HashMap::new();
    root_attrs.insert("viewportWidth".into(), "108".into());
    root_attrs.insert("viewportHeight".into(), "108".into());
    let mut path_attrs = HashMap::new();
    path_attrs.insert("pathData".into(), "M24,24 L84,24 L84,84 L24,84 Z".into());
    path_attrs.insert("fillColor".into(), "#FFFFFFFF".into());
    let node = VecXmlNode {
        name: "vector".into(),
        attrs: root_attrs,
        children: vec![VecXmlNode {
            name: "path".into(),
            attrs: path_attrs,
            children: Vec::new(),
        }],
    };
    let svg = vector_xml_to_svg(&node, &|_| None).expect("SVG should generate");
    let (png, opt_svg) =
        composite_adaptive_icon(Some(IconLayer::Color(0xFF1E88E5)), Some(IconLayer::Svg(svg)))
            .expect("Adaptive icon composite should succeed");
    assert!(opt_svg.is_some());
    let img = image::load_from_memory(&png).unwrap().to_rgba8();
    assert_eq!(img.width(), 256);
    assert_eq!(img.height(), 256);
    // 中心为白色前景，边角为蓝色背景
    assert_eq!(img.get_pixel(128, 128)[0], 255);
    assert!(img.get_pixel(4, 4)[2] > 200);

    // 2. 测试双包 Diff、Markdown 报告与新增 C FFI
    let dir = temp_dir("diff_ffi");
    let p1 = dir.join("v1.aar");
    let p2 = dir.join("v2.aar");
    for (p, ver, perm) in [
        (&p1, "1.0.0", "android.permission.INTERNET"),
        (&p2, "2.0.0", "android.permission.CAMERA"),
    ] {
        let mut zip = ZipWriter::new(File::create(p).unwrap());
        let opts = SimpleFileOptions::default();
        let m = format!(
            r#"<?xml version="1.0"?><manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.demo.lib" android:versionName="{ver}"><uses-permission android:name="{perm}"/></manifest>"#
        );
        zip.start_file("AndroidManifest.xml", opts).unwrap();
        zip.write_all(m.as_bytes()).unwrap();
        zip.finish().unwrap();
    }

    let diff = applook_core::diff_paths(&p1, &p2).unwrap();
    assert_eq!(diff.permissions_added.len(), 1);
    assert_eq!(diff.permissions_added[0].risk, "high");
    assert_eq!(diff.permissions_removed.len(), 1);

    let md = applook_core::render_markdown_for_path_with_lang(&p2, Some("zh-Hans")).unwrap();
    assert!(md.contains("com.demo.lib"));
    assert!(md.contains("[HIGH]"));

    unsafe {
        let c1 = CString::new(p1.to_str().unwrap()).unwrap();
        let c2 = CString::new(p2.to_str().unwrap()).unwrap();
        let lang = CString::new("zh-Hans").unwrap();

        let dj = applook_core::ffi::applook_diff_json(c1.as_ptr(), c2.as_ptr());
        assert!(!dj.is_null());
        let dj_str = CStr::from_ptr(dj).to_str().unwrap();
        assert!(dj_str.contains("permissions_added"));
        applook_core::ffi::applook_free_string(dj);

        let dh = applook_core::ffi::applook_diff_html_with_lang(
            c1.as_ptr(),
            c2.as_ptr(),
            std::ptr::null(),
            lang.as_ptr(),
        );
        assert!(!dh.is_null());
        let dh_str = CStr::from_ptr(dh).to_str().unwrap();
        assert!(dh_str.contains("应用包版本对比"));
        applook_core::ffi::applook_free_string(dh);

        let rmd = applook_core::ffi::applook_render_markdown_with_lang(c2.as_ptr(), lang.as_ptr());
        assert!(!rmd.is_null());
        let rmd_str = CStr::from_ptr(rmd).to_str().unwrap();
        assert!(rmd_str.contains("## 基本信息"));
        applook_core::ffi::applook_free_string(rmd);
    }

    let _ = fs::remove_dir_all(&dir);
}

fn build_synthetic_png(w: u32, h: u32, rgb: [u8; 3]) -> Vec<u8> {
    let img = image::RgbaImage::from_fn(w, h, |x, y| {
        let r = rgb[0].saturating_add(((x * 40) / w.max(1)) as u8);
        let g = rgb[1].saturating_add(((y * 40) / h.max(1)) as u8);
        image::Rgba([r, g, rgb[2], 255])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

fn build_cnt_blob(pkg_type: u32, content_id: &str, items: &[(u32, &str, Vec<u8>)]) -> Vec<u8> {
    let mut name_table = Vec::new();
    let mut name_offs = Vec::new();
    for (_, name, _) in items {
        name_offs.push(name_table.len() as u32);
        name_table.extend_from_slice(name.as_bytes());
        name_table.push(0);
    }

    let entry_count = items.len() + 1;
    let entry_table_off = 0x100u32;
    let mut data_off = entry_table_off as usize + entry_count * 32;
    let mut entries_raw = Vec::new();
    let mut payload = Vec::new();

    // Name table entry (id = 0x200)
    entries_raw.extend_from_slice(&0x200u32.to_be_bytes());
    entries_raw.extend_from_slice(&0u32.to_be_bytes());
    entries_raw.extend_from_slice(&0u32.to_be_bytes());
    entries_raw.extend_from_slice(&0u32.to_be_bytes());
    entries_raw.extend_from_slice(&(data_off as u32).to_be_bytes());
    entries_raw.extend_from_slice(&(name_table.len() as u32).to_be_bytes());
    entries_raw.extend_from_slice(&0u64.to_be_bytes());
    payload.extend_from_slice(&name_table);
    data_off += name_table.len();

    for ((id, _, bytes), &noff) in items.iter().zip(name_offs.iter()) {
        entries_raw.extend_from_slice(&id.to_be_bytes());
        entries_raw.extend_from_slice(&noff.to_be_bytes());
        entries_raw.extend_from_slice(&0u32.to_be_bytes());
        entries_raw.extend_from_slice(&0u32.to_be_bytes());
        entries_raw.extend_from_slice(&(data_off as u32).to_be_bytes());
        entries_raw.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        entries_raw.extend_from_slice(&0u64.to_be_bytes());
        payload.extend_from_slice(bytes);
        data_off += bytes.len();
    }

    let mut hdr = vec![0u8; 0x100];
    hdr[0..4].copy_from_slice(b"\x7fCNT");
    hdr[0x04..0x08].copy_from_slice(&pkg_type.to_be_bytes());
    hdr[0x10..0x14].copy_from_slice(&(entry_count as u32).to_be_bytes());
    hdr[0x14..0x18].copy_from_slice(&(entry_count as u32).to_be_bytes());
    hdr[0x18..0x1C].copy_from_slice(&entry_table_off.to_be_bytes());
    let cid_bytes = content_id.as_bytes();
    let take = cid_bytes.len().min(48);
    hdr[0x40..0x40 + take].copy_from_slice(&cid_bytes[..take]);

    let mut out = hdr;
    out.extend_from_slice(&entries_raw);
    out.extend_from_slice(&payload);
    out
}

fn build_sfo_blob(kvs: &[(&str, &str)], u32_kvs: &[(&str, u32)]) -> Vec<u8> {
    let mut keys = Vec::new();
    let mut data = Vec::new();
    let mut index = Vec::new();

    for (k, v) in kvs {
        let key_rel = keys.len() as u16;
        keys.extend_from_slice(k.as_bytes());
        keys.push(0);
        let data_rel = data.len() as u32;
        data.extend_from_slice(v.as_bytes());
        data.push(0);
        let dlen = (v.len() + 1) as u32;
        while data.len() % 4 != 0 {
            data.push(0);
        }
        index.push((key_rel, 0x0204u16, dlen, dlen, data_rel));
    }
    for (k, v) in u32_kvs {
        let key_rel = keys.len() as u16;
        keys.extend_from_slice(k.as_bytes());
        keys.push(0);
        let data_rel = data.len() as u32;
        data.extend_from_slice(&v.to_le_bytes());
        index.push((key_rel, 0x0404u16, 4u32, 4u32, data_rel));
    }
    while keys.len() % 4 != 0 {
        keys.push(0);
    }
    let key_off = (20 + index.len() * 16) as u32;
    let data_off = key_off + keys.len() as u32;

    let mut out = Vec::new();
    out.extend_from_slice(b"\x00PSF");
    out.extend_from_slice(&0x0000_0101u32.to_le_bytes());
    out.extend_from_slice(&key_off.to_le_bytes());
    out.extend_from_slice(&data_off.to_le_bytes());
    out.extend_from_slice(&(index.len() as u32).to_le_bytes());
    for (kr, fmt, dl, dm, doff) in index {
        out.extend_from_slice(&kr.to_le_bytes());
        out.extend_from_slice(&fmt.to_le_bytes());
        out.extend_from_slice(&dl.to_le_bytes());
        out.extend_from_slice(&dm.to_le_bytes());
        out.extend_from_slice(&doff.to_le_bytes());
    }
    out.extend_from_slice(&keys);
    out.extend_from_slice(&data);
    out
}

fn build_ucp_blob(meta_json: &[u8], icon_png: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; 0x40 + 64 * 3];
    out[0..4].copy_from_slice(b"\xb2(\xc6\x0a");

    let meta_off = out.len() as u32;
    out.extend_from_slice(meta_json);
    while !out.len().is_multiple_of(16) {
        out.push(0);
    }
    let icon_off = out.len() as u32;
    out.extend_from_slice(icon_png);

    let e0 = 0x40;
    out[e0 + 4..e0 + 8].copy_from_slice(&meta_off.to_be_bytes());
    out[e0 + 12..e0 + 16].copy_from_slice(&(meta_json.len() as u32).to_be_bytes());
    let n0 = b"tropmeta_en-US.json";
    out[e0 + 32..e0 + 32 + n0.len()].copy_from_slice(n0);

    let e1 = 0x40 + 64;
    out[e1 + 4..e1 + 8].copy_from_slice(&icon_off.to_be_bytes());
    out[e1 + 12..e1 + 16].copy_from_slice(&(icon_png.len() as u32).to_be_bytes());
    let n1 = b"TROP000.PNG";
    out[e1 + 32..e1 + 32 + n1.len()].copy_from_slice(n1);

    out
}

#[test]
fn test_ps5_fih_pkg_trophies_icon_and_magic_disambiguation() {
    let dir = temp_dir("ps5_fih");
    let pkg_path = dir.join("silksong_demo.pkg");

    let param_json = r#"{
        "titleId": "PPSA12544",
        "contentId": "EP1805-PPSA12544_00-HKSILKSONGPS5000",
        "conceptId": "10005908",
        "contentVersion": "01.000.010",
        "masterVersion": "01.02",
        "applicationCategoryType": 0,
        "applicationDrmType": "standard",
        "requiredSystemSoftwareVersion": "0x0900000000000000",
        "sdkVersion": "0x0900000000000000",
        "localizedParameters": {
            "defaultLanguage": "en-US",
            "en-US": { "titleName": "Hollow Knight: Silksong" },
            "zh-Hans": { "titleName": "空洞骑士：丝之歌" }
        }
    }"#.as_bytes();
    let icon_png = build_synthetic_png(64, 64, [210, 48, 62]);
    let pic1_png = build_synthetic_png(128, 72, [40, 20, 48]);
    let ucp_meta = br#"{
        "npCommunicationId": "NPWR51746_00",
        "trophies": [
            {"trophyId": 0, "trophyGrade": "Platinum", "trophyName": "True Hunter", "trophyDetail": "Earn all other trophies.", "trophyHidden": false},
            {"trophyId": 1, "trophyGrade": "Gold", "trophyName": "Weaver Queen", "trophyDetail": "Defeat the final sentinel.", "trophyHidden": true}
        ]
    }"#;
    let ucp = build_ucp_blob(ucp_meta, &icon_png);

    let cnt = build_cnt_blob(
        0x0000_0001,
        "EP1805-PPSA12544_00-HKSILKSONGPS5000",
        &[
            (0x2000, "param.json", param_json.to_vec()),
            (0x1200, "icon0.png", icon_png),
            (0x1240, "pic1.png", pic1_png),
            (0x1400, "trophy00.ucp", ucp),
        ],
    );

    let mut fih = vec![0u8; 0x100];
    fih[0..4].copy_from_slice(b"\x7fFIH");
    fih[5] = 0x00;
    fih[0x10..0x18].copy_from_slice(&0x10000u64.to_le_bytes());
    fih[0x18..0x20].copy_from_slice(&(2500u64 * 1024 * 1024).to_le_bytes());
    fih[0x58..0x60].copy_from_slice(&0x100u64.to_le_bytes());
    fih.extend_from_slice(&cnt);
    fs::write(&pkg_path, &fih).unwrap();

    let info = applook_core::inspect_path(&pkg_path).unwrap();
    assert_eq!(info.kind, PackageKind::Ps5Pkg);
    assert_eq!(info.badge, "PS5");
    assert_eq!(info.app_name.as_deref(), Some("Hollow Knight: Silksong"));
    assert!(info.icon_png_bytes.is_some());

    let game = info.game.as_ref().expect("game metadata missing");
    assert_eq!(game.title_id.as_deref(), Some("PPSA12544"));
    assert_eq!(game.region.as_deref(), Some("Europe"));
    assert_eq!(game.required_firmware.as_deref(), Some("9.00"));
    assert_eq!(game.is_official, Some(false));
    assert_eq!(game.trophies.as_ref().unwrap().total, 2);
    assert_eq!(game.trophies.as_ref().unwrap().platinum, 1);
    assert_eq!(game.media_images.len(), 2);

    let icon = applook_core::extract_icon_png(&pkg_path, 128).unwrap();
    assert!(icon.is_some());

    let html = applook_core::render_html_for_path_with_lang(&pkg_path, None, Some("zh-Hans")).unwrap();
    assert!(html.contains("gp-shell"));
    assert!(html.contains("PPSA12544"));
    assert!(html.contains("True Hunter"));
    assert!(html.contains("applookCard"));

    // 验证游戏包 Markdown 导出与双包 Diff 报告包含游戏专属字段
    let md = applook_core::render_markdown_for_path_with_lang(&pkg_path, Some("zh-Hans")).unwrap();
    assert!(md.contains("PPSA12544"));
    assert!(md.contains("奖杯列表"));
    assert!(md.contains("True Hunter"));
    assert!(md.contains("Suggested Filename"));

    let diff_html =
        applook_core::render_diff_html_for_paths_with_lang(&pkg_path, &pkg_path, None, Some("zh-Hans"))
            .unwrap();
    assert!(diff_html.contains("Title ID"));
    assert!(diff_html.contains("PPSA12544"));
    assert!(diff_html.contains("奖杯数量"));

    unsafe {
        let cp = CString::new(pkg_path.to_str().unwrap()).unwrap();
        let b = applook_core::ffi::applook_detect_badge(cp.as_ptr());
        assert_eq!(CStr::from_ptr(b).to_str().unwrap(), "PS5");
        applook_core::ffi::applook_free_string(b);

        let sug = applook_core::ffi::applook_suggest_filename(cp.as_ptr(), std::ptr::null());
        let sug_s = CStr::from_ptr(sug).to_str().unwrap();
        assert!(sug_s.contains("PPSA12544") && sug_s.ends_with(".pkg"));
        applook_core::ffi::applook_free_string(sug);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ps4_cnt_pkg_and_esfm_trophy_decryption() {
    use applook_core::formats::aes128::Aes128;

    let dir = temp_dir("ps4_cnt");
    let pkg_path = dir.join("cusa_game.pkg");

    let sfo = build_sfo_blob(
        &[
            ("TITLE", "Bloodborne"),
            ("TITLE_ID", "CUSA00207"),
            ("CONTENT_ID", "EP9000-CUSA00207_00-BLOODBORNE0000EU"),
            ("CATEGORY", "gd"),
            ("VERSION", "01.00"),
            ("APP_VER", "01.09"),
            ("PUBTOOLINFO", "c_date=20151120,sdk_ver=02508001"),
        ],
        &[("SYSTEM_VER", 0x0505_0000)],
    );

    let npid = "NPWR07450_00";
    let xml = b"<trophyconf><npcommid>NPWR07450_00</npcommid><trophy id=\"000\" ttype=\"P\" hidden=\"no\"><name>Yharnam Sunrise</name><detail>All trophies acquired.</detail></trophy></trophyconf>";
    let pad_len = 16 - (xml.len() % 16);
    let mut padded = xml.to_vec();
    padded.resize(xml.len() + pad_len, pad_len as u8);

    let trophy_key: [u8; 16] = [
        0x21, 0xf4, 0x1a, 0x6b, 0xad, 0x8a, 0x1d, 0x3e,
        0xca, 0x7a, 0xd5, 0x86, 0xc1, 0x01, 0xb7, 0xa9,
    ];
    let mut np_blk = [0u8; 16];
    np_blk[..npid.len()].copy_from_slice(npid.as_bytes());
    let ckey: [u8; 16] = Aes128::new(&trophy_key)
        .encrypt_cbc_nopad(&[0u8; 16], &np_blk)
        .try_into()
        .unwrap();
    let iv = [0x33u8; 16];
    let mut esfm = iv.to_vec();
    esfm.extend_from_slice(&Aes128::new(&ckey).encrypt_cbc_nopad(&iv, &padded));

    let trp_total = 0x38 + 0x40 + esfm.len();
    let mut trp = vec![0u8; 0x38 + 0x40];
    trp[0..4].copy_from_slice(b"\xdc\xa2M\x00");
    trp[4..8].copy_from_slice(&1u32.to_be_bytes());
    trp[8..16].copy_from_slice(&(trp_total as u64).to_be_bytes());
    trp[0x14..0x18].copy_from_slice(&0x40u32.to_be_bytes());
    trp[0x38 + 8..0x38 + 16].copy_from_slice(&((0x38 + 0x40) as u64).to_be_bytes());
    trp[0x38 + 16..0x38 + 24].copy_from_slice(&(esfm.len() as u64).to_be_bytes());
    trp[0x38 + 40..0x38 + 49].copy_from_slice(b"TROP.ESFM");
    trp.extend_from_slice(&esfm);

    let cnt = build_cnt_blob(
        0x8100_0001,
        "EP9000-CUSA00207_00-BLOODBORNE0000EU",
        &[
            (0x1000, "param.sfo", sfo),
            (0x0402, "nptitle.dat", b"HEADER_NPWR07450_00_TAIL".to_vec()),
            (0x1400, "trophy00.trp", trp.clone()),
        ],
    );
    fs::write(&pkg_path, &cnt).unwrap();

    let info = applook_core::inspect_path(&pkg_path).unwrap();
    assert_eq!(info.kind, PackageKind::Ps4Pkg);
    let game = info.game.as_ref().unwrap();
    assert_eq!(info.app_name.as_deref(), Some("Bloodborne"));
    assert_eq!(game.is_official, Some(true));
    assert_eq!(game.required_firmware.as_deref(), Some("5.05"));
    assert_eq!(game.build_date.as_deref(), Some("2015-11-20"));
    let tr = game.trophies.as_ref().expect("ESFM trophy should decrypt");
    assert_eq!(tr.total, 1);
    assert_eq!(tr.items[0].name, "Yharnam Sunrise");
    // 同时构造一个不含 nptitle.dat、且在 TRP 尾部藏入未登记 PNG 的变体，验证暴力 NPWR 恢复与图标雕刻
    let hidden_icon = build_synthetic_png(64, 64, [240, 180, 30]);
    let mut trp_no_hint = trp.clone();
    trp_no_hint.extend_from_slice(&hidden_icon);
    let trp_total_2 = trp_no_hint.len() as u64;
    trp_no_hint[8..16].copy_from_slice(&trp_total_2.to_be_bytes());
    let cnt_no_hint = build_cnt_blob(
        0x8100_0001,
        "EP9000-CUSA00207_00-BLOODBORNE0000EU",
        &[
            (0x1000, "param.sfo", build_sfo_blob(&[("TITLE", "Bloodborne"), ("TITLE_ID", "CUSA00207")], &[])),
            (0x1400, "trophy00.trp", trp_no_hint),
        ],
    );
    let pkg_no_hint = dir.join("cusa_no_nptitle.pkg");
    fs::write(&pkg_no_hint, &cnt_no_hint).unwrap();
    let info2 = applook_core::inspect_path(&pkg_no_hint).unwrap();
    let tr2 = info2
        .game
        .as_ref()
        .and_then(|g| g.trophies.as_ref())
        .expect("should bruteforce NPWR07450_00 without nptitle.dat");
    assert_eq!(tr2.np_comm_id.as_deref(), Some("NPWR07450_00"));
    assert_eq!(tr2.items[0].name, "Yharnam Sunrise");
    assert!(tr2.items[0].icon_base64.is_some(), "should carve hidden trophy PNG");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_ps3_npdrm_retail_pkg_decryption() {
    use applook_core::formats::aes128::Aes128;

    let dir = temp_dir("ps3_pkg");
    let pkg_path = dir.join("ps3_retail.pkg");

    let sfo = build_sfo_blob(
        &[
            ("TITLE", "Demon's Souls"),
            ("TITLE_ID", "BLES00932"),
            ("VERSION", "01.04"),
            ("PS3_SYSTEM_VER", "03.4000"),
        ],
        &[],
    );
    let icon = build_synthetic_png(32, 32, [60, 80, 140]);

    let mut plain = vec![0u8; 64];
    let n0_off = plain.len() as u32;
    let n0 = b"PARAM.SFO";
    plain.extend_from_slice(n0);
    let n1_off = plain.len() as u32;
    let n1 = b"ICON0.PNG";
    plain.extend_from_slice(n1);
    let f0_off = plain.len() as u64;
    plain.extend_from_slice(&sfo);
    let f1_off = plain.len() as u64;
    plain.extend_from_slice(&icon);

    plain[0..4].copy_from_slice(&n0_off.to_be_bytes());
    plain[4..8].copy_from_slice(&(n0.len() as u32).to_be_bytes());
    plain[8..16].copy_from_slice(&f0_off.to_be_bytes());
    plain[16..24].copy_from_slice(&(sfo.len() as u64).to_be_bytes());

    plain[32..36].copy_from_slice(&n1_off.to_be_bytes());
    plain[36..40].copy_from_slice(&(n1.len() as u32).to_be_bytes());
    plain[40..48].copy_from_slice(&f1_off.to_be_bytes());
    plain[48..56].copy_from_slice(&(icon.len() as u64).to_be_bytes());

    let riv = [0x5Au8; 16];
    let ps3_key: [u8; 16] = [
        0x2e, 0x7b, 0x71, 0xd7, 0xc9, 0xc9, 0xa1, 0x4e,
        0xa3, 0x22, 0x1f, 0x18, 0x88, 0x28, 0xb8, 0xf8,
    ];
    let enc_data = Aes128::new(&ps3_key).apply_ctr(&riv, 0, &plain);

    let mut hdr = vec![0u8; 128];
    hdr[0..4].copy_from_slice(b"\x7fPKG");
    hdr[4..6].copy_from_slice(&0x8000u16.to_be_bytes());
    hdr[6..8].copy_from_slice(&1u16.to_be_bytes());
    hdr[20..24].copy_from_slice(&2u32.to_be_bytes());
    hdr[32..40].copy_from_slice(&128u64.to_be_bytes());
    hdr[40..48].copy_from_slice(&(enc_data.len() as u64).to_be_bytes());
    let cid = b"EP0700-BLES00932_00-DEMONSSOULSPATCH";
    hdr[48..48 + cid.len()].copy_from_slice(cid);
    hdr[112..128].copy_from_slice(&riv);
    hdr.extend_from_slice(&enc_data);
    fs::write(&pkg_path, &hdr).unwrap();

    let info = applook_core::inspect_path(&pkg_path).unwrap();
    assert_eq!(info.kind, PackageKind::Ps3Pkg);
    assert_eq!(info.app_name.as_deref(), Some("Demon's Souls"));
    assert!(info.icon_png_bytes.is_some());
    assert_eq!(info.game.as_ref().unwrap().title_id.as_deref(), Some("BLES00932"));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_switch_nsp_xbox360_and_rename_revert() {
    let dir = temp_dir("switch_x360_rename");

    // 使用合成占位 Title ID，避免开发机本地已缓存真实游戏元数据时覆盖文件名回退断言
    let nsp_path = dir.join("Zelda TOTK [0100999988887000][v65536].nsp");
    let cnmt_xml = br#"<ContentMeta><Type>Application</Type><Id>0x0100999988887000</Id><Version>65536</Version><RequiredSystemVersion>1074266112</RequiredSystemVersion><Content><Type>Control</Type><Id>abcdef0123456789</Id></Content></ContentMeta>"#;
    let strtab = b"meta.cnmt.xml\0abcdef0123456789.nca\0";
    let mut nsp = Vec::new();
    nsp.extend_from_slice(b"PFS0");
    nsp.extend_from_slice(&2u32.to_le_bytes());
    nsp.extend_from_slice(&(strtab.len() as u32).to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(&0u64.to_le_bytes());
    nsp.extend_from_slice(&(cnmt_xml.len() as u64).to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(&(cnmt_xml.len() as u64).to_le_bytes());
    nsp.extend_from_slice(&32u64.to_le_bytes());
    nsp.extend_from_slice(&14u32.to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(strtab);
    nsp.extend_from_slice(cnmt_xml);
    nsp.extend_from_slice(&[0u8; 32]);
    fs::write(&nsp_path, &nsp).unwrap();

    let nsp_info = applook_core::inspect_path(&nsp_path).unwrap();
    assert_eq!(nsp_info.kind, PackageKind::SwitchNsp);
    assert_eq!(nsp_info.app_name.as_deref(), Some("Zelda TOTK"));
    assert_eq!(
        nsp_info.game.as_ref().unwrap().title_id.as_deref(),
        Some("0100999988887000")
    );
    assert_eq!(nsp_info.game.as_ref().unwrap().files[1].codec.as_deref(), Some("Control"));

    let stfs_path = dir.join("4D530AA4_LIVE");
    let mut stfs = vec![0u8; 0x3000];
    stfs[0..4].copy_from_slice(b"LIVE");
    stfs[0x344..0x348].copy_from_slice(&0x0000_7000u32.to_be_bytes());
    stfs[0x354..0x358].copy_from_slice(&0x1234_5678u32.to_be_bytes());
    stfs[0x360..0x364].copy_from_slice(&0x4D53_0AA4u32.to_be_bytes());
    let title_u16: Vec<u8> = "Forza Motorsport 4"
        .encode_utf16()
        .flat_map(|u| u.to_be_bytes())
        .collect();
    stfs[0x411..0x411 + title_u16.len()].copy_from_slice(&title_u16);
    let thumb_png = build_synthetic_png(32, 32, [20, 150, 60]);
    stfs[0x171A..0x171A + thumb_png.len()].copy_from_slice(&thumb_png);
    fs::write(&stfs_path, &stfs).unwrap();

    let x360_info = applook_core::inspect_path(&stfs_path).unwrap();
    assert_eq!(x360_info.kind, PackageKind::Xbox360Pkg);
    assert_eq!(x360_info.app_name.as_deref(), Some("Forza Motorsport 4"));
    assert!(x360_info.icon_png_bytes.is_some());

    let plan = applook_core::rename::plan_single_rename(&nsp_path, None).unwrap();
    assert!(plan.changed);
    let (cnt, log_p) = applook_core::rename::apply_rename_plan(std::slice::from_ref(&plan), Some(&dir)).unwrap();
    assert_eq!(cnt, 1);
    let log_file = log_p.expect("revert log should be written");
    assert!(std::path::Path::new(&plan.new_path).exists());

    let reverted = applook_core::rename::revert_rename_log(&log_file, false).unwrap();
    assert_eq!(reverted.len(), 1);
    assert!(reverted[0].changed);
    assert!(nsp_path.exists());

    let _ = fs::remove_dir_all(&dir);
}

/// 构造最小可用的合成 exFAT 卷（含 `sce_sys/param.json` 与 `sce_sys/icon0.png`）
fn build_minimal_ps5_exfat(param_json: &[u8], icon_png: &[u8]) -> Vec<u8> {
    let bps: usize = 512;
    let spc: usize = 8; // 每簇 4096 字节
    let csz: usize = bps * spc;
    let fat_off: usize = 24;
    let fat_len: usize = 8;
    let heap_off: usize = 32; // cluster 2 起始扇区
    // cluster 2: root dir (含 sce_sys)
    // cluster 3: sce_sys dir (含 param.json 与 icon0.png)
    // cluster 4: param.json 数据
    // cluster 5: icon0.png 数据
    let total_clusters = 8usize;
    let mut img = vec![0u8; (heap_off + total_clusters * spc) * bps];

    // Boot Sector
    img[3..11].copy_from_slice(b"EXFAT   ");
    img[80..84].copy_from_slice(&(fat_off as u32).to_le_bytes());
    img[84..88].copy_from_slice(&(fat_len as u32).to_le_bytes());
    img[88..92].copy_from_slice(&(heap_off as u32).to_le_bytes());
    img[92..96].copy_from_slice(&(total_clusters as u32).to_le_bytes());
    img[96..100].copy_from_slice(&2u32.to_le_bytes()); // root_cluster = 2
    img[108] = 9; // 2^9 = 512 bytes/sector
    img[109] = 3; // 2^3 = 8 sectors/cluster
    img[510] = 0x55;
    img[511] = 0xAA;

    // FAT 表（各簇均为单簇 EOF = 0xFFFFFFFF）
    let fat_base = fat_off * bps;
    for cl in [2usize, 3, 4, 5] {
        img[fat_base + cl * 4..fat_base + cl * 4 + 4].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    }

    let push_exfat_entry = |buf: &mut [u8], slot: &mut usize, name: &str, is_dir: bool, first_cl: u32, size: u64| {
        let utf16: Vec<u16> = name.encode_utf16().collect();
        let name_slots = utf16.len().div_ceil(15);
        // 0x85 File Entry
        let p = *slot * 32;
        buf[p] = 0x85;
        buf[p + 1] = (1 + name_slots) as u8;
        let attr: u16 = if is_dir { 0x0010 } else { 0x0020 };
        buf[p + 4..p + 6].copy_from_slice(&attr.to_le_bytes());
        *slot += 1;

        // 0xC0 Stream Extension
        let p = *slot * 32;
        buf[p] = 0xC0;
        buf[p + 1] = 0x03; // NoFatChain + AllocationPossible
        buf[p + 3] = utf16.len() as u8;
        buf[p + 8..p + 16].copy_from_slice(&size.to_le_bytes());
        buf[p + 20..p + 24].copy_from_slice(&first_cl.to_le_bytes());
        buf[p + 24..p + 32].copy_from_slice(&size.to_le_bytes());
        *slot += 1;

        // 0xC1 File Name Entries
        for chunk in utf16.chunks(15) {
            let p = *slot * 32;
            buf[p] = 0xC1;
            for (i, ch) in chunk.iter().enumerate() {
                buf[p + 2 + i * 2..p + 4 + i * 2].copy_from_slice(&ch.to_le_bytes());
            }
            *slot += 1;
        }
    };

    let cluster_off = |cl: usize| -> usize { (heap_off + (cl - 2) * spc) * bps };

    // Root dir (cluster 2): sce_sys -> cluster 3
    let mut rslot = 0usize;
    let r_off = cluster_off(2);
    push_exfat_entry(&mut img[r_off..r_off + csz], &mut rslot, "sce_sys", true, 3, csz as u64);

    // sce_sys dir (cluster 3): param.json -> cluster 4, icon0.png -> cluster 5
    let mut sslot = 0usize;
    let s_off = cluster_off(3);
    push_exfat_entry(&mut img[s_off..s_off + csz], &mut sslot, "param.json", false, 4, param_json.len() as u64);
    push_exfat_entry(&mut img[s_off..s_off + csz], &mut sslot, "icon0.png", false, 5, icon_png.len() as u64);

    // 写入文件数据
    let p_off = cluster_off(4);
    img[p_off..p_off + param_json.len()].copy_from_slice(param_json);
    let i_off = cluster_off(5);
    img[i_off..i_off + icon_png.len()].copy_from_slice(icon_png);

    img
}

#[test]
fn test_ps5_ffpfsc_compressed_pfs_and_badge() {
    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;

    let dir = temp_dir("ps5_ffpfsc");
    let ff_path = dir.join("astro.ffpfsc");

    let param_json = br#"{
        "titleId": "PPSA21564",
        "contentId": "UP9000-PPSA21564_00-ASTROBOTGAME0000",
        "contentVersion": "01.006.000",
        "masterVersion": "01.00",
        "requiredSystemSoftwareVersion": "0x09400000",
        "applicationCategoryType": 0,
        "localizedParameters": {
            "defaultLanguage": "en-US",
            "en-US": { "titleName": "ASTRO BOT" }
        }
    }"#;
    let icon = build_synthetic_png(64, 64, [37, 99, 235]);
    let exfat = build_minimal_ps5_exfat(param_json, &icon);

    // 打包为 PFSC 压缩块流（位于 0x1000 对齐偏移，单块 65536 字节 zlib 压缩）
    let block_sz: usize = 65536;
    let mut comp_blocks: Vec<Vec<u8>> = Vec::new();
    for chunk in exfat.chunks(block_sz) {
        let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
        enc.write_all(chunk).unwrap();
        comp_blocks.push(enc.finish().unwrap());
    }

    let pfsc_base = 0x1000usize;
    let ptr_table_off = 0x400usize;
    let data_rel_start = ptr_table_off + (comp_blocks.len() + 1) * 8;
    let mut pfsc = vec![0u8; pfsc_base + data_rel_start];
    pfsc[pfsc_base..pfsc_base + 4].copy_from_slice(b"PFSC");
    pfsc[pfsc_base + 12..pfsc_base + 16].copy_from_slice(&(block_sz as u32).to_le_bytes());
    pfsc[pfsc_base + 24..pfsc_base + 32].copy_from_slice(&(ptr_table_off as u64).to_le_bytes());
    pfsc[pfsc_base + 40..pfsc_base + 48].copy_from_slice(&(exfat.len() as u64).to_le_bytes());

    let mut cur_rel = data_rel_start as u64;
    for (idx, blk) in comp_blocks.iter().enumerate() {
        let tp = pfsc_base + ptr_table_off + idx * 8;
        pfsc[tp..tp + 8].copy_from_slice(&cur_rel.to_le_bytes());
        pfsc.extend_from_slice(blk);
        cur_rel += blk.len() as u64;
    }
    let end_tp = pfsc_base + ptr_table_off + comp_blocks.len() * 8;
    pfsc[end_tp..end_tp + 8].copy_from_slice(&cur_rel.to_le_bytes());
    fs::write(&ff_path, &pfsc).unwrap();

    let info = applook_core::inspect_path(&ff_path).expect("应成功解析 .ffpfsc");
    assert_eq!(info.kind, PackageKind::Ps5Ffpfsc);
    assert_eq!(info.badge, "PFSC");
    assert_eq!(info.app_name.as_deref(), Some("ASTRO BOT"));
    assert_eq!(info.game.as_ref().unwrap().title_id.as_deref(), Some("PPSA21564"));
    assert!(info.icon_png_bytes.is_some());

    // 流式图标提取与 FFI 徽章识别
    let icon_fast = applook_core::extract_icon_png(&ff_path, 128).unwrap();
    assert!(icon_fast.is_some(), ".ffpfsc 流式图标提取应成功");

    let c_path = CString::new(ff_path.to_str().unwrap()).unwrap();
    unsafe {
        let b_ptr = applook_core::ffi::applook_detect_badge(c_path.as_ptr());
        assert!(!b_ptr.is_null());
        assert_eq!(CStr::from_ptr(b_ptr).to_str().unwrap(), "PFSC");
        applook_core::ffi::applook_free_string(b_ptr);
    }

    let _ = fs::remove_dir_all(&dir);
}

/// 构造 ISO9660 目录项字节流（单扇区）
fn build_iso_dir_sector(entries: &[(&str, u32, u32, bool)]) -> Vec<u8> {
    let mut sec = vec![0u8; 2048];
    let mut pos = 0usize;
    for &(name, lba, size, is_dir) in entries {
        let nb = name.as_bytes();
        let rec_len = (33 + nb.len() + 1) & !1;
        sec[pos] = rec_len as u8;
        sec[pos + 2..pos + 6].copy_from_slice(&lba.to_le_bytes());
        sec[pos + 6..pos + 10].copy_from_slice(&lba.to_be_bytes());
        sec[pos + 10..pos + 14].copy_from_slice(&size.to_le_bytes());
        sec[pos + 14..pos + 18].copy_from_slice(&size.to_be_bytes());
        sec[pos + 25] = if is_dir { 0x02 } else { 0x00 };
        sec[pos + 32] = nb.len() as u8;
        sec[pos + 33..pos + 33 + nb.len()].copy_from_slice(nb);
        pos += rec_len;
    }
    sec
}

/// 构造最小 ISO9660 镜像：Sector 16=PVD，Sector 18=Root Dir，其余数据扇区紧随其后
fn build_minimal_iso(vol_id: &str, root_dir: &[u8], extra_sectors: &[(u32, &[u8])]) -> Vec<u8> {
    let max_sec = extra_sectors
        .iter()
        .map(|(lba, data)| *lba as usize + data.len().div_ceil(2048).max(1))
        .max()
        .unwrap_or(20)
        .max(20);
    let mut img = vec![0u8; max_sec * 2048];

    // Sector 16: Primary Volume Descriptor
    let pvd = 16 * 2048;
    img[pvd] = 1;
    img[pvd + 1..pvd + 6].copy_from_slice(b"CD001");
    img[pvd + 6] = 1;
    let vb = vol_id.as_bytes();
    let vlen = vb.len().min(32);
    img[pvd + 40..pvd + 40 + vlen].copy_from_slice(&vb[..vlen]);
    // Root Directory Record @ PVD+156
    img[pvd + 156] = 34;
    img[pvd + 156 + 2..pvd + 156 + 6].copy_from_slice(&18u32.to_le_bytes());
    img[pvd + 156 + 10..pvd + 156 + 14].copy_from_slice(&2048u32.to_le_bytes());
    img[pvd + 156 + 25] = 0x02;

    // Sector 18: Root Dir
    img[18 * 2048..18 * 2048 + root_dir.len().min(2048)]
        .copy_from_slice(&root_dir[..root_dir.len().min(2048)]);

    for &(lba, data) in extra_sectors {
        let off = (lba as usize) * 2048;
        img[off..off + data.len()].copy_from_slice(data);
    }
    img
}

#[test]
fn test_ps2_ps3_xbox360_isos_and_generic_iso_rejection() {
    let dir = temp_dir("game_isos");

    // 1. PS2 ISO
    let ps2_path = dir.join("ShadowOfTheColossus.iso");
    let cnf = b"BOOT2 = cdrom0:\\SLUS_211.38;1\r\nVER = 1.01\r\nVMODE = NTSC\r\n";
    let ps2_root = build_iso_dir_sector(&[("SYSTEM.CNF;1", 19, cnf.len() as u32, false)]);
    let ps2_img = build_minimal_iso("SLUS_21138", &ps2_root, &[(19, cnf)]);
    fs::write(&ps2_path, &ps2_img).unwrap();

    assert!(applook_core::is_supported_path(&ps2_path));
    let ps2_info = applook_core::inspect_path(&ps2_path).unwrap();
    assert_eq!(ps2_info.kind, PackageKind::Ps2Iso);
    assert_eq!(ps2_info.game.as_ref().unwrap().title_id.as_deref(), Some("SLUS-21138"));
    assert_eq!(ps2_info.version_name.as_deref(), Some("1.01"));
    assert_eq!(ps2_info.game.as_ref().unwrap().region_short.as_deref(), Some("US"));

    // 2. PS3 ISO
    let ps3_path = dir.join("TheLastOfUs_PS3.iso");
    let sfo = build_sfo_blob(
        &[
            ("TITLE", "The Last of Us"),
            ("TITLE_ID", "BCUS98174"),
            ("VERSION", "01.11"),
            ("PS3_SYSTEM_VER", "04.4100"),
        ],
        &[],
    );
    let icon = build_synthetic_png(64, 64, [200, 120, 40]);
    let ps3_sub = build_iso_dir_sector(&[
        ("PARAM.SFO;1", 21, sfo.len() as u32, false),
        ("ICON0.PNG;1", 22, icon.len() as u32, false),
    ]);
    let ps3_root = build_iso_dir_sector(&[
        ("PS3_DISC.SFB;1", 20, 16, false),
        ("PS3_GAME", 19, 2048, true),
    ]);
    let ps3_img = build_minimal_iso(
        "PS3VOLUME",
        &ps3_root,
        &[(19, &ps3_sub), (20, b".SFB012345678901"), (21, &sfo), (22, &icon)],
    );
    fs::write(&ps3_path, &ps3_img).unwrap();

    let ps3_info = applook_core::inspect_path(&ps3_path).unwrap();
    assert_eq!(ps3_info.kind, PackageKind::Ps3Iso);
    assert_eq!(ps3_info.app_name.as_deref(), Some("The Last of Us"));
    assert_eq!(ps3_info.game.as_ref().unwrap().title_id.as_deref(), Some("BCUS98174"));
    assert!(ps3_info.icon_png_bytes.is_some());
    assert!(applook_core::extract_icon_png(&ps3_path, 128).unwrap().is_some());

    // 3. Xbox 360 XDVDFS ISO
    let x360_path = dir.join("Halo3.iso");
    let mut xiso = vec![0u8; 40 * 2048];
    let pvd32 = 32 * 2048;
    xiso[pvd32..pvd32 + 20].copy_from_slice(b"MICROSOFT*XBOX*MEDIA");
    xiso[pvd32 + 0x14..pvd32 + 0x18].copy_from_slice(&33u32.to_le_bytes()); // root sector 33
    xiso[pvd32 + 0x18..pvd32 + 0x1C].copy_from_slice(&64u32.to_le_bytes()); // root size 64

    // Root dir @ sector 33: 单节点 default.xex -> sector 34
    let r33 = 33 * 2048;
    xiso[r33 + 4..r33 + 8].copy_from_slice(&34u32.to_le_bytes());
    xiso[r33 + 8..r33 + 12].copy_from_slice(&256u32.to_le_bytes());
    xiso[r33 + 12] = 0x20;
    xiso[r33 + 13] = 11;
    xiso[r33 + 14..r33 + 25].copy_from_slice(b"default.xex");

    // 最小 XEX2 头 @ sector 34（含 Execution Info header 0x00040006）
    let x34 = 34 * 2048;
    xiso[x34..x34 + 4].copy_from_slice(b"XEX2");
    xiso[x34 + 0x14..x34 + 0x18].copy_from_slice(&1u32.to_be_bytes()); // 1 optional header
    xiso[x34 + 0x18..x34 + 0x1C].copy_from_slice(&0x0004_0006u32.to_be_bytes());
    xiso[x34 + 0x1C..x34 + 0x20].copy_from_slice(&0x40u32.to_be_bytes()); // exec info @ +0x40
    let ex = x34 + 0x40;
    xiso[ex..ex + 4].copy_from_slice(&0xAABB_CCDDu32.to_be_bytes()); // MediaID
    xiso[ex + 4..ex + 8].copy_from_slice(&0x1002_0300u32.to_be_bytes()); // Version
    xiso[ex + 8..ex + 12].copy_from_slice(&0x1000_0000u32.to_be_bytes()); // BaseVersion
    xiso[ex + 12..ex + 16].copy_from_slice(&0x4D53_07E6u32.to_be_bytes()); // TitleID Halo 3
    fs::write(&x360_path, &xiso).unwrap();

    let x360_info = applook_core::inspect_path(&x360_path).unwrap();
    assert_eq!(x360_info.kind, PackageKind::Xbox360Iso);
    assert_eq!(x360_info.game.as_ref().unwrap().title_id.as_deref(), Some("4D5307E6"));
    assert_eq!(x360_info.game.as_ref().unwrap().media_id.as_deref(), Some("AABBCCDD"));

    // 4. 普通非游戏 ISO 严禁被误识别劫持
    let plain_iso = dir.join("ubuntu-installer.iso");
    let plain_root = build_iso_dir_sector(&[("README.TXT;1", 19, 12, false)]);
    let plain_img = build_minimal_iso("UBUNTU_24", &plain_root, &[(19, b"hello ubuntu")]);
    fs::write(&plain_iso, &plain_img).unwrap();
    assert!(!applook_core::is_supported_path(&plain_iso));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_extracted_game_folders_ps5_ps3_wiiu_x360god() {
    let dir = temp_dir("game_folders");
    let icon = build_synthetic_png(64, 64, [24, 144, 255]);

    // 1. PS5 App Folder
    let ps5_dir = dir.join("PPSA10001_Game");
    fs::create_dir_all(ps5_dir.join("sce_sys")).unwrap();
    fs::write(
        ps5_dir.join("sce_sys/param.json"),
        br#"{"titleId":"PPSA10001","contentId":"UP0001-PPSA10001_00-DEMO000000000001","contentVersion":"01.002.000","localizedParameters":{"defaultLanguage":"en-US","en-US":{"titleName":"PS5 Folder Demo"}}}"#,
    )
    .unwrap();
    fs::write(ps5_dir.join("sce_sys/icon0.png"), &icon).unwrap();
    assert!(applook_core::is_supported_path(&ps5_dir));
    let ps5_info = applook_core::inspect_path(&ps5_dir).unwrap();
    assert_eq!(ps5_info.kind, PackageKind::Ps5Folder);
    assert_eq!(ps5_info.app_name.as_deref(), Some("PS5 Folder Demo"));
    assert!(ps5_info.icon_png_bytes.is_some());

    // 2. PS3 Game Folder
    let ps3_dir = dir.join("BLUS30001_Game");
    fs::create_dir_all(ps3_dir.join("PS3_GAME")).unwrap();
    let sfo = build_sfo_blob(&[("TITLE", "Metal Gear Solid 4"), ("TITLE_ID", "BLUS30109"), ("VERSION", "02.00")], &[]);
    fs::write(ps3_dir.join("PS3_GAME/PARAM.SFO"), &sfo).unwrap();
    fs::write(ps3_dir.join("PS3_GAME/ICON0.PNG"), &icon).unwrap();
    let ps3_info = applook_core::inspect_path(&ps3_dir).unwrap();
    assert_eq!(ps3_info.kind, PackageKind::Ps3Folder);
    assert_eq!(ps3_info.app_name.as_deref(), Some("Metal Gear Solid 4"));
    assert_eq!(ps3_info.game.as_ref().unwrap().title_id.as_deref(), Some("BLUS30109"));

    // 3. Wii U NUS Folder (RSA-2048 sigtype 0x00010004, header @ 0x140)
    let wiiu_dir = dir.join("BotW_WiiU");
    fs::create_dir_all(&wiiu_dir).unwrap();
    let mut tmd = vec![0u8; 0x240];
    tmd[0..4].copy_from_slice(&0x0001_0004u32.to_be_bytes());
    let h = 0x140;
    // Title ID: 00050000101C9400 (Base Game)
    tmd[h + 0x4C..h + 0x54].copy_from_slice(&0x0005_0000_101C_9400u64.to_be_bytes());
    tmd[h + 0x9C..h + 0x9E].copy_from_slice(&32u16.to_be_bytes()); // version 32
    tmd[h + 0x9E..h + 0xA0].copy_from_slice(&12u16.to_be_bytes()); // 12 contents
    fs::write(wiiu_dir.join("title.tmd"), &tmd).unwrap();
    let wiiu_info = applook_core::inspect_path(&wiiu_dir).unwrap();
    assert_eq!(wiiu_info.kind, PackageKind::WiiuFolder);
    assert_eq!(wiiu_info.game.as_ref().unwrap().title_id.as_deref(), Some("00050000101C9400"));
    assert_eq!(wiiu_info.game.as_ref().unwrap().category.as_deref(), Some("Base Game (NUS)"));

    // 4. Xbox 360 GOD Folder
    let god_dir = dir.join("4D5307E6");
    let god_sub = god_dir.join("00007000");
    fs::create_dir_all(god_sub.join("AABBCCDD.data")).unwrap();
    let mut stfs = vec![0u8; 0x2000];
    stfs[0..4].copy_from_slice(b"LIVE");
    stfs[0x344..0x348].copy_from_slice(&0x0000_7000u32.to_be_bytes());
    stfs[0x360..0x364].copy_from_slice(&0x4D53_07E6u32.to_be_bytes());
    let t_u16: Vec<u8> = "Halo 3 GOD".encode_utf16().flat_map(|u| u.to_be_bytes()).collect();
    stfs[0x411..0x411 + t_u16.len()].copy_from_slice(&t_u16);
    fs::write(god_sub.join("AABBCCDD"), &stfs).unwrap();
    fs::write(god_sub.join("AABBCCDD.data/Data0000"), vec![0u8; 4096]).unwrap();

    let god_info = applook_core::inspect_path(&god_dir).unwrap();
    assert_eq!(god_info.kind, PackageKind::Xbox360Pkg);
    assert_eq!(god_info.app_name.as_deref(), Some("Halo 3 GOD"));
    assert_eq!(god_info.game.as_ref().unwrap().container.as_deref(), Some("Xbox 360 GOD Folder"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn test_batch_rename_ffi_and_14_lang_game_html() {
    let dir = temp_dir("batch_ffi_i18n");
    let nsp_path = dir.join("messy_name.nsp");
    let cnmt_xml = br#"<ContentMeta><Type>Application</Type><Id>0x0100123456789000</Id><Version>131072</Version></ContentMeta>"#;
    let strtab = b"meta.cnmt.xml\0";
    let mut nsp = Vec::new();
    nsp.extend_from_slice(b"PFS0");
    nsp.extend_from_slice(&1u32.to_le_bytes());
    nsp.extend_from_slice(&(strtab.len() as u32).to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(&0u64.to_le_bytes());
    nsp.extend_from_slice(&(cnmt_xml.len() as u64).to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(&0u32.to_le_bytes());
    nsp.extend_from_slice(strtab);
    nsp.extend_from_slice(cnmt_xml);
    fs::write(&nsp_path, &nsp).unwrap();

    // 1. 验证全部 14 种语言渲染游戏 HTML 无异常且包含各自语种标签
    let info = applook_core::inspect_path(&nsp_path).unwrap();
    let cases = [
        (applook_core::i18n::Lang::En, "lang=\"en\"", "dir=\"ltr\"", "Export Card PNG"),
        (applook_core::i18n::Lang::ZhHans, "lang=\"zh-CN\"", "dir=\"ltr\"", "导出分享图"),
        (applook_core::i18n::Lang::ZhHant, "lang=\"zh-Hant\"", "dir=\"ltr\"", "匯出分享圖"),
        (applook_core::i18n::Lang::Ja, "lang=\"ja\"", "dir=\"ltr\"", "共有カード PNG"),
        (applook_core::i18n::Lang::Ko, "lang=\"ko\"", "dir=\"ltr\"", "공유 카드 PNG"),
        (applook_core::i18n::Lang::De, "lang=\"de\"", "dir=\"ltr\"", "Karte als PNG"),
        (applook_core::i18n::Lang::Es, "lang=\"es\"", "dir=\"ltr\"", "Exportar tarjeta PNG"),
        (applook_core::i18n::Lang::Fr, "lang=\"fr\"", "dir=\"ltr\"", "Exporter carte PNG"),
        (applook_core::i18n::Lang::Pt, "lang=\"pt\"", "dir=\"ltr\"", "Exportar card PNG"),
        (applook_core::i18n::Lang::Ru, "lang=\"ru\"", "dir=\"ltr\"", "Карточка PNG"),
        (applook_core::i18n::Lang::Ar, "lang=\"ar\"", "dir=\"rtl\"", "تصدير بطاقة PNG"),
        (applook_core::i18n::Lang::It, "lang=\"it\"", "dir=\"ltr\"", "Esporta scheda PNG"),
        (applook_core::i18n::Lang::Tr, "lang=\"tr\"", "dir=\"ltr\"", "Kart PNG Dışa Aktar"),
        (applook_core::i18n::Lang::Vi, "lang=\"vi\"", "dir=\"ltr\"", "Xuất thẻ PNG"),
    ];
    for (lang, exp_lang, exp_dir, exp_btn) in cases {
        let html = applook_core::render::render_package_html_localized(&info, None, lang);
        assert!(html.contains(exp_lang), "missing {exp_lang}");
        assert!(html.contains(exp_dir), "missing {exp_dir}");
        assert!(html.contains(exp_btn), "missing {exp_btn}");
    }

    // 2. 验证批量重命名 3 个 C FFI：plan -> apply -> revert
    let c_dir = CString::new(dir.to_str().unwrap()).unwrap();
    let c_pat = CString::new("{orig} [{tid}]").unwrap();
    unsafe {
        let plan_ptr = applook_core::ffi::applook_plan_batch_rename_json(c_dir.as_ptr(), 0, c_pat.as_ptr());
        assert!(!plan_ptr.is_null());
        let plan_str = CStr::from_ptr(plan_ptr).to_str().unwrap().to_string();
        applook_core::ffi::applook_free_string(plan_ptr);

        let plan_v: serde_json::Value = serde_json::from_str(&plan_str).unwrap();
        assert!(plan_v["error"].is_null());
        let items_json = serde_json::to_string(&plan_v["items"]).unwrap();
        assert_eq!(plan_v["items"].as_array().unwrap().len(), 1);
        assert!(plan_v["items"][0]["new_path"].as_str().unwrap().ends_with("messy_name [0100123456789000].nsp"));

        let c_items = CString::new(items_json).unwrap();
        let apply_ptr = applook_core::ffi::applook_apply_batch_rename_json(c_items.as_ptr(), c_dir.as_ptr());
        assert!(!apply_ptr.is_null());
        let apply_str = CStr::from_ptr(apply_ptr).to_str().unwrap().to_string();
        applook_core::ffi::applook_free_string(apply_ptr);

        let apply_v: serde_json::Value = serde_json::from_str(&apply_str).unwrap();
        assert_eq!(apply_v["applied"].as_u64(), Some(1));
        let log_path = apply_v["log_path"].as_str().expect("应生成回滚日志");
        assert!(dir.join("messy_name [0100123456789000].nsp").exists());

        let c_log = CString::new(log_path).unwrap();
        let rev_ptr = applook_core::ffi::applook_revert_rename_log_json(c_log.as_ptr(), 0);
        assert!(!rev_ptr.is_null());
        let rev_str = CStr::from_ptr(rev_ptr).to_str().unwrap().to_string();
        applook_core::ffi::applook_free_string(rev_ptr);

        let rev_v: serde_json::Value = serde_json::from_str(&rev_str).unwrap();
        assert!(rev_v["error"].is_null());
        assert!(nsp_path.exists(), "FFI 撤销后应还原原始文件名");
    }

    let _ = fs::remove_dir_all(&dir);
}

/// 构造真实 PS5 UCP v1 格式二进制块（0x10=count, 0x14=0x40, 0x60起 32B名+u64BE偏移+u64BE大小+16B标志）
fn build_real_ps5_ucp_v1(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let table_off = 0x60usize;
    let mut data_off = table_off + entries.len() * 0x40;
    let mut data_blob = Vec::new();
    let mut table = Vec::with_capacity(entries.len() * 0x40);
    for (name, bytes) in entries {
        let mut row = [0u8; 0x40];
        let nb = name.as_bytes();
        let take = nb.len().min(31);
        row[..take].copy_from_slice(&nb[..take]);
        row[32..40].copy_from_slice(&(data_off as u64).to_be_bytes());
        row[40..48].copy_from_slice(&(bytes.len() as u64).to_be_bytes());
        table.extend_from_slice(&row);
        data_blob.extend_from_slice(bytes);
        data_off += bytes.len();
        while !data_off.is_multiple_of(16) {
            data_blob.push(0);
            data_off += 1;
        }
    }
    let total = table_off + table.len() + data_blob.len();
    let mut out = vec![0u8; 0x60];
    out[0..4].copy_from_slice(b"\xb2(\xc6\x0a");
    out[4..8].copy_from_slice(&1u32.to_be_bytes());
    out[8..16].copy_from_slice(&(total as u64).to_be_bytes());
    out[0x10..0x14].copy_from_slice(&(entries.len() as u32).to_be_bytes());
    out[0x14..0x18].copy_from_slice(&0x40u32.to_be_bytes());
    out.extend_from_slice(&table);
    out.extend_from_slice(&data_blob);
    out
}

#[test]
fn test_ps5_real_ucp_v1_tropconf_tropmeta_dds_and_export() {
    let dir = temp_dir("ps5_ucp_v1");
    let pkg_path = dir.join("ps5_real_v1.pkg");

    let param_json = br#"{
        "titleId": "PPSA04027",
        "contentId": "EP4497-PPSA04027_00-00000000000000N1",
        "conceptId": "234567",
        "contentVersion": "02.310.100",
        "masterVersion": "01.00",
        "applicationCategoryType": 0,
        "applicationDrmType": "standard",
        "requiredSystemSoftwareVersion": "0x1300000000000000",
        "sdkVersion": "0x1300000000000000",
        "pubtools": { "creationDate": "2026-12-17 13:45:37", "toolVersion": "2.79" },
        "localizedParameters": {
            "defaultLanguage": "en-US",
            "en-US": { "titleName": "Cyberpunk 2077" }
        }
    }"#;
    let icon_png = build_synthetic_png(64, 64, [245, 220, 40]);
    let grp_png = build_synthetic_png(64, 64, [30, 120, 220]);
    let trop0_png = build_synthetic_png(64, 64, [200, 180, 255]);
    let trop1_png = build_synthetic_png(64, 64, [180, 120, 60]);

    let tropconf = br#"{
        "schemaVersion": "1.00",
        "trophyNpCommId": "NPWR24695_00",
        "defaultLanguage": "en-US",
        "groups": [{"id": "0001"}],
        "trophies": [
            {"id": "0000", "hidden": false, "grade": "P"},
            {"id": "0001", "hidden": true, "grade": "G", "groupId": "0001"}
        ]
    }"#;
    let tropmeta_zh = r#"{
        "schemaVersion": "0.90",
        "trophyNpCommId": "NPWR24695_00",
        "metadata": {
            "titleMetadata": {"name": "赛博朋克 2077"},
            "groupMetadata": [{"id": "0001", "name": "《往日之影》"}],
            "trophyMetadata": [
                {"id": "0000", "name": "永不消逝", "detail": "解锁所有奖杯。"},
                {"id": "0001", "name": "狗镇传奇", "detail": "完成往日之影主线。"}
            ]
        }
    }"#.as_bytes();
    let tropmeta_en = br#"{
        "schemaVersion": "0.90",
        "trophyNpCommId": "NPWR24695_00",
        "metadata": {
            "titleMetadata": {"name": "Cyberpunk 2077"},
            "groupMetadata": [{"id": "0001", "name": "Phantom Liberty"}],
            "trophyMetadata": [
                {"id": "0000", "name": "Never Fade Away", "detail": "Unlock all trophies."},
                {"id": "0001", "name": "Dogtown Legend", "detail": "Finish Phantom Liberty."}
            ]
        }
    }"#;

    let trophy_ucp = build_real_ps5_ucp_v1(&[
        ("icon0_en-US.png", &grp_png),
        ("trop0000.png", &trop0_png),
        ("trop0001.png", &trop1_png),
        ("tropconf.json", tropconf),
        ("tropmeta_en-US.json", tropmeta_en),
        ("tropmeta_zh-Hans.json", tropmeta_zh),
    ]);
    let uds_decoy = build_real_ps5_ucp_v1(&[("uds.json", br#"{"events":[]}"#)]);

    // 合成 DX10 BC7 3840x2160 DDS 头
    let mut dds_hdr = vec![0u8; 148];
    dds_hdr[0..4].copy_from_slice(b"DDS ");
    dds_hdr[12..16].copy_from_slice(&2160u32.to_le_bytes());
    dds_hdr[16..20].copy_from_slice(&3840u32.to_le_bytes());
    dds_hdr[80..84].copy_from_slice(&4u32.to_le_bytes());
    dds_hdr[84..88].copy_from_slice(b"DX10");
    dds_hdr[128..132].copy_from_slice(&98u32.to_le_bytes());

    let cnt = build_cnt_blob(
        0x0000_0001,
        "EP4497-PPSA04027_00-00000000000000N1",
        &[
            (0x14a0, "uds/uds00.ucp", uds_decoy),
            (0x1480, "trophy2/trophy00.ucp", trophy_ucp),
            (0x2000, "param.json", param_json.to_vec()),
            (0x1200, "icon0.png", icon_png),
            (0x12a0, "pic0.dds", dds_hdr),
        ],
    );

    let mut fih = vec![0u8; 0x100];
    fih[0..4].copy_from_slice(b"\x7fFIH");
    fih[0x58..0x60].copy_from_slice(&0x100u64.to_le_bytes());
    fih.extend_from_slice(&cnt);
    fs::write(&pkg_path, &fih).unwrap();

    let info = applook_core::inspect_path(&pkg_path).unwrap();
    let game = info.game.as_ref().unwrap();
    assert_eq!(game.build_date.as_deref(), Some("2026-12-17"));
    assert_eq!(game.required_firmware.as_deref(), Some("13.00"));
    assert!(game
        .files
        .iter()
        .any(|f| f.path == "pic0.dds" && f.codec.as_deref() == Some("DDS · BC7 3840×2160")));

    let tr = game.trophies.as_ref().expect("real PS5 UCP v1 should parse");
    assert_eq!(tr.np_comm_id.as_deref(), Some("NPWR24695_00"));
    assert_eq!(tr.total, 2);
    assert_eq!(tr.platinum, 1);
    assert_eq!(tr.gold, 1);
    assert_eq!(tr.icon_count, 2);
    assert!(tr.group_icon_base64.is_some());
    assert_eq!(tr.selected_language.as_deref(), Some("zh-Hans"));
    assert_eq!(tr.items[0].name, "永不消逝");
    assert_eq!(tr.items[1].group_name.as_deref(), Some("《往日之影》"));
    assert!(tr.items[1].hidden);

    let extracted = applook_core::formats::game_ps::extract_ps_pkg_entry_bytes(&pkg_path, "param.json")
        .expect("should extract param.json");
    assert!(String::from_utf8_lossy(&extracted).contains("PPSA04027"));

    let icon_out = dir.join("exported_icons");
    let count = applook_core::formats::game_ps::export_ps_pkg_trophy_icons(&pkg_path, &icon_out).unwrap();
    assert_eq!(count, 3);
    assert!(icon_out.join("trop0000.png").is_file());

    let _ = fs::remove_dir_all(&dir);
}
