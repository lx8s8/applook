//! 纯 Rust ELF 原生库 (.so) 解析器：提取位宽、CPU 架构与 Android 15+ 16KB 页对齐状态

/// ELF 头部与 PT_LOAD 段的页对齐检查结果
#[derive(Debug, Clone)]
pub struct ElfInspectResult {
    pub is_64bit: bool,
    pub machine: &'static str,
    pub min_load_align: Option<u64>,
    /// 所有 PT_LOAD 段的 p_align 是否均 >= 16384 (16 KB)
    pub page_16kb_aligned: bool,
}

impl ElfInspectResult {
    pub fn format_summary(&self) -> String {
        let bits = if self.is_64bit { "ELF64" } else { "ELF32" };
        format!("{bits} {}", self.machine)
    }
}

/// 仅需传入 .so 文件前若干 KB（建议 8~16 KB），即可安全完成 ELF Header 与 PT_LOAD 扫描
pub fn inspect_elf_header(buf: &[u8]) -> Option<ElfInspectResult> {
    if buf.len() < 52 || &buf[0..4] != b"\x7fELF" {
        return None;
    }
    let class = buf[4]; // 1 = ELF32, 2 = ELF64
    let endian = buf[5]; // 1 = Little Endian, 2 = Big Endian
    let le = match endian {
        1 => true,
        2 => false,
        _ => return None,
    };

    let read_u16 = |off: usize| -> Option<u16> {
        let b: [u8; 2] = buf.get(off..off + 2)?.try_into().ok()?;
        Some(if le {
            u16::from_le_bytes(b)
        } else {
            u16::from_be_bytes(b)
        })
    };
    let read_u32 = |off: usize| -> Option<u32> {
        let b: [u8; 4] = buf.get(off..off + 4)?.try_into().ok()?;
        Some(if le {
            u32::from_le_bytes(b)
        } else {
            u32::from_be_bytes(b)
        })
    };
    let read_u64 = |off: usize| -> Option<u64> {
        let b: [u8; 8] = buf.get(off..off + 8)?.try_into().ok()?;
        Some(if le {
            u64::from_le_bytes(b)
        } else {
            u64::from_be_bytes(b)
        })
    };

    let e_machine = read_u16(18)?;
    let machine = match e_machine {
        3 => "x86",
        40 => "ARM",
        62 => "x86_64",
        183 => "AArch64",
        243 => "RISC-V",
        _ => "Unknown",
    };

    let (is_64bit, phoff, phentsize, phnum) = match class {
        1 => {
            let phoff = read_u32(28)? as usize;
            let phentsize = read_u16(42)? as usize;
            let phnum = read_u16(44)? as usize;
            (false, phoff, phentsize, phnum)
        }
        2 => {
            if buf.len() < 64 {
                return None;
            }
            let phoff = read_u64(32)? as usize;
            let phentsize = read_u16(54)? as usize;
            let phnum = read_u16(56)? as usize;
            (true, phoff, phentsize, phnum)
        }
        _ => return None,
    };

    // 遍历 Program Headers 检查全部 PT_LOAD (p_type == 1) 的 p_align
    let mut min_align: Option<u64> = None;
    let max_headers = phnum.min(64);
    for i in 0..max_headers {
        let off = phoff.checked_add(i.checked_mul(phentsize)?)?;
        let Some(p_type) = read_u32(off) else {
            break;
        };
        if p_type != 1 {
            continue;
        }
        let p_align = if is_64bit {
            // Elf64_Phdr: p_align 位于偏移 48
            read_u64(off + 48)?
        } else {
            // Elf32_Phdr: p_align 位于偏移 28
            read_u32(off + 28)? as u64
        };
        if p_align > 0 {
            min_align = Some(match min_align {
                Some(cur) => cur.min(p_align),
                None => p_align,
            });
        }
    }

    // 16 KB (0x4000) 对齐仅对 64 位原生库（特别是 AArch64 / x86_64）生效
    let page_16kb_aligned = is_64bit && min_align.map_or(false, |a| a >= 16384);

    Some(ElfInspectResult {
        is_64bit,
        machine,
        min_load_align: min_align,
        page_16kb_aligned,
    })
}
