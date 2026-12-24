//! applook-cli：命令行调试工具，用于快速检查应用包解析结果并导出 HTML 预览

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        eprintln!(
            "Usage:\n  applook-cli <file_path> [--json] [--html <out.html>] [--icon <out.png>] [--lang <locale>]"
        );
        process::exit(1);
    }

    let path = Path::new(&args[0]);
    let mut emit_json = false;
    let mut html_out: Option<String> = None;
    let mut icon_out: Option<String> = None;
    let mut lang_arg: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--json" => emit_json = true,
            "--html" if i + 1 < args.len() => {
                html_out = Some(args[i + 1].clone());
                i += 1;
            }
            "--icon" if i + 1 < args.len() => {
                icon_out = Some(args[i + 1].clone());
                i += 1;
            }
            "--lang" if i + 1 < args.len() => {
                lang_arg = Some(args[i + 1].clone());
                i += 1;
            }
            other => {
                eprintln!("Unknown option: {other}");
                process::exit(2);
            }
        }
        i += 1;
    }

    let info = match applook_core::inspect_path(path) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("解析失败: {e}");
            process::exit(1);
        }
    };

    if let Some(out) = html_out {
        let lang = applook_core::i18n::Lang::resolve(lang_arg.as_deref());
        let html = applook_core::render::render_package_html_localized(&info, None, lang);
        if let Err(e) = fs::write(&out, html) {
            eprintln!("Failed to write HTML: {e}");
            process::exit(1);
        }
        eprintln!("HTML preview exported to: {out}");
    }

    if let Some(out) = icon_out {
        if let Some(png) = &info.icon_png_bytes {
            if let Err(e) = fs::write(&out, png) {
                eprintln!("写入图标失败: {e}");
                process::exit(1);
            }
            eprintln!("已导出 PNG 图标至: {out}");
        } else {
            eprintln!("该应用包未提取到图标");
        }
    }

    if emit_json {
        println!("{}", serde_json::to_string_pretty(&info).unwrap());
    } else {
        println!("类型: {}", info.kind_label);
        println!("名称: {}", info.app_name.as_deref().unwrap_or("-"));
        println!("包名: {}", info.package_id.as_deref().unwrap_or("-"));
        println!(
            "版本: {} ({})",
            info.version_name.as_deref().unwrap_or("-"),
            info.version_code.as_deref().unwrap_or("-")
        );
        println!("最低系统: {}", info.min_os.as_deref().unwrap_or("-"));
        println!("目标系统: {}", info.target_os.as_deref().unwrap_or("-"));
        if !info.architectures.is_empty() {
            println!("架构: {}", info.architectures.join(", "));
        }
        if !info.permissions.is_empty() {
            println!("权限数: {}", info.permissions.len());
        }
        if !info.certificates.is_empty() {
            println!("证书数: {}", info.certificates.len());
        }
    }
}
