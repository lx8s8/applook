//! 纯 Rust iOS/macOS Mach-O 与 Fat Universal Binary 静态体检解析器
//! 参考 BinaryExplorer / IPAAuditor：提取真实架构切片、FairPlay 加密状态、PIE 安全编译选项、链接库与最低系统版本。

use std::collections::BTreeSet;

use crate::model::MachoAnalysis;

const FAT_MAGIC: u32 = 0xCAFE_BABE;
const FAT_CIGAM: u32 = 0xBEBA_FECA;
const MH_MAGIC: u32 = 0xFEED_FACE;
const MH_CIGAM: u32 = 0xCEFA_EDFE;
const MH_MAGIC_64: u32 = 0xFEED_FACF;
const MH_CIGAM_64: u32 = 0xCFFA_EDFE;

const MH_PIE: u32 = 0x0020_0000;

const LC_LOAD_DYLIB: u32 = 0x0000_000C;
const LC_LOAD_WEAK_DYLIB: u32 = 0x8000_0018;
const LC_REEXPORT_DYLIB: u32 = 0x8000_001F;
const LC_RPATH: u32 = 0x8000_001C;
const LC_ENCRYPTION_INFO: u32 = 0x0000_0021;
const LC_ENCRYPTION_INFO_64: u32 = 0x0000_002C;
const LC_VERSION_MIN_IPHONEOS: u32 = 0x0000_0025;
const LC_VERSION_MIN_MACOSX: u32 = 0x0000_0024;
const LC_BUILD_VERSION: u32 = 0x0000_0032;

/// 解析 Mach-O（或 Fat Universal Binary）前部缓冲区（建议 512 KB，避免读取整包二进制）
pub fn inspect_macho(executable_name: &str, buf: &[u8]) -> Option<MachoAnalysis> {
    if buf.len() < 32 {
        return None;
    }

    let mut result = MachoAnalysis {
        executable_name: executable_name.to_string(),
        ..Default::default()
    };

    let magic_be = u32::from_be_bytes(buf[0..4].try_into().ok()?);
    let mut slices: Vec<&[u8]> = Vec::new();
    let mut arch_set = BTreeSet::new();

    if magic_be == FAT_MAGIC || magic_be == FAT_CIGAM {
        // Fat Universal Binary：头部固定大端序
        let nfat = u32::from_be_bytes(buf[4..8].try_into().ok()?) as usize;
        for i in 0..nfat.min(16) {
            let off = 8 + i * 20;
            if off + 20 > buf.len() {
                break;
            }
            let cputype = u32::from_be_bytes(buf[off..off + 4].try_into().ok()?);
            let cpusubtype = u32::from_be_bytes(buf[off + 4..off + 8].try_into().ok()?);
            let slice_off = u32::from_be_bytes(buf[off + 8..off + 12].try_into().ok()?) as usize;
            let slice_size = u32::from_be_bytes(buf[off + 12..off + 16].try_into().ok()?) as usize;

            arch_set.insert(cpu_name(cputype, cpusubtype).to_string());
            if slice_off < buf.len() {
                let end = slice_off.saturating_add(slice_size).min(buf.len());
                slices.push(&buf[slice_off..end]);
            }
        }
    } else {
        slices.push(buf);
    }

    let mut dylibs = BTreeSet::new();
    let mut rpaths = BTreeSet::new();
    let mut parsed_any = false;

    for slice in slices {
        if parse_single_macho_slice(slice, &mut result, &mut arch_set, &mut dylibs, &mut rpaths) {
            parsed_any = true;
        }
    }

    if !parsed_any && arch_set.is_empty() {
        return None;
    }

    result.architectures = arch_set.into_iter().collect();
    result.linked_dylibs = dylibs.into_iter().collect();
    result.rpaths = rpaths.into_iter().collect();
    Some(result)
}

fn parse_single_macho_slice(
    buf: &[u8],
    out: &mut MachoAnalysis,
    arch_set: &mut BTreeSet<String>,
    dylibs: &mut BTreeSet<String>,
    rpaths: &mut BTreeSet<String>,
) -> bool {
    if buf.len() < 32 {
        return false;
    }
    let magic = u32::from_le_bytes(buf[0..4].try_into().unwrap_or([0; 4]));
    let (is_64, le) = match magic {
        MH_MAGIC_64 => (true, true),
        MH_CIGAM_64 => (true, false),
        MH_MAGIC => (false, true),
        MH_CIGAM => (false, false),
        _ => return false,
    };

    let read_u32 = |off: usize| -> Option<u32> {
        let b: [u8; 4] = buf.get(off..off + 4)?.try_into().ok()?;
        Some(if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    };

    let cputype = match read_u32(4) {
        Some(v) => v,
        None => return false,
    };
    let cpusubtype = read_u32(8).unwrap_or(0);
    let ncmds = read_u32(16).unwrap_or(0) as usize;
    let flags = read_u32(24).unwrap_or(0);

    arch_set.insert(cpu_name(cputype, cpusubtype).to_string());
    if out.pie.is_none() {
        out.pie = Some((flags & MH_PIE) != 0);
    }

    let mut pos = if is_64 { 32usize } else { 28usize };
    for _ in 0..ncmds.min(4096) {
        let Some(cmd) = read_u32(pos) else { break };
        let Some(cmdsize) = read_u32(pos + 4).map(|v| v as usize) else {
            break;
        };
        if cmdsize < 8 || pos + cmdsize > buf.len() {
            break;
        }
        let lc = &buf[pos..pos + cmdsize];

        match cmd {
            LC_ENCRYPTION_INFO | LC_ENCRYPTION_INFO_64 => {
                // cryptid 位于 offset 16（32/64 结构前 20 字节布局一致）
                if let Some(cryptid) = read_u32(pos + 16) {
                    // 若存在任意已加密切片则标记为加密
                    out.encrypted = Some(out.encrypted.unwrap_or(false) || cryptid != 0);
                }
            }
            LC_LOAD_DYLIB | LC_LOAD_WEAK_DYLIB | LC_REEXPORT_DYLIB => {
                if let Some(str_off) = read_u32(pos + 8).map(|v| v as usize) {
                    if str_off < lc.len() {
                        let name = read_c_string(&lc[str_off..]);
                        if !name.is_empty() {
                            if name.contains("libswiftCore") || name.contains("SwiftUI") {
                                out.uses_swift = true;
                            }
                            if name.contains("libobjc") || name.contains("Foundation.framework") {
                                out.uses_objc = true;
                            }
                            dylibs.insert(name);
                        }
                    }
                }
            }
            LC_RPATH => {
                if let Some(str_off) = read_u32(pos + 8).map(|v| v as usize) {
                    if str_off < lc.len() {
                        let rp = read_c_string(&lc[str_off..]);
                        if !rp.is_empty() {
                            rpaths.insert(rp);
                        }
                    }
                }
            }
            LC_BUILD_VERSION => {
                if cmdsize >= 24 {
                    let platform = read_u32(pos + 8).unwrap_or(0);
                    let minos = read_u32(pos + 12).unwrap_or(0);
                    let sdk = read_u32(pos + 16).unwrap_or(0);
                    let pname = match platform {
                        1 => "macOS",
                        2 => "iOS",
                        3 => "tvOS",
                        4 => "watchOS",
                        6 => "Mac Catalyst",
                        7 => "iOS Simulator",
                        11 => "visionOS",
                        _ => "Apple OS",
                    };
                    if out.min_os_from_binary.is_none() && minos != 0 {
                        out.min_os_from_binary = Some(format!("{pname} {}", format_macho_ver(minos)));
                    }
                    if out.sdk_from_binary.is_none() && sdk != 0 {
                        out.sdk_from_binary = Some(format!("{pname} SDK {}", format_macho_ver(sdk)));
                    }
                }
            }
            LC_VERSION_MIN_IPHONEOS | LC_VERSION_MIN_MACOSX => {
                if cmdsize >= 16 {
                    let ver = read_u32(pos + 8).unwrap_or(0);
                    let sdk = read_u32(pos + 12).unwrap_or(0);
                    let pname = if cmd == LC_VERSION_MIN_IPHONEOS {
                        "iOS"
                    } else {
                        "macOS"
                    };
                    if out.min_os_from_binary.is_none() && ver != 0 {
                        out.min_os_from_binary = Some(format!("{pname} {}", format_macho_ver(ver)));
                    }
                    if out.sdk_from_binary.is_none() && sdk != 0 {
                        out.sdk_from_binary = Some(format!("{pname} SDK {}", format_macho_ver(sdk)));
                    }
                }
            }
            _ => {}
        }

        pos += cmdsize;
    }

    true
}

fn cpu_name(cputype: u32, cpusubtype: u32) -> &'static str {
    let sub = cpusubtype & 0x00FF_FFFF;
    match cputype {
        0x0100_000C => {
            if sub == 2 {
                "arm64e"
            } else {
                "arm64"
            }
        }
        0x0200_000C => "arm64_32",
        0x0100_0007 => "x86_64",
        12 => match sub {
            11 => "armv7s",
            9 => "armv7",
            _ => "arm",
        },
        7 => "i386",
        _ => "unknown",
    }
}

fn format_macho_ver(v: u32) -> String {
    let major = (v >> 16) & 0xFFFF;
    let minor = (v >> 8) & 0xFF;
    let patch = v & 0xFF;
    if patch > 0 {
        format!("{major}.{minor}.{patch}")
    } else {
        format!("{major}.{minor}")
    }
}

fn read_c_string(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}
