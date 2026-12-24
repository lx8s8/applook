//! applook-cli：命令行调试与审计工具，支持单包解析、Markdown/HTML/PNG 导出及双包 Diff 对比

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        eprintln!(
            "Usage:\n  \
             applook-cli <file_path> [--json] [--html <out.html>] [--md <out.md>] [--icon <out.png>] [--lang <locale>]\n  \
             applook-cli --diff <old_pkg> <new_pkg> [--json] [--html <out.html>] [--lang <locale>]"
        );
        process::exit(1);
    }

    // 双包 Diff 模式
    if args[0] == "--diff" {
        if args.len() < 3 {
            eprintln!("Usage: applook-cli --diff <old_pkg> <new_pkg> [--json] [--html <out.html>] [--lang <locale>]");
            process::exit(2);
        }
        let old_p = Path::new(&args[1]);
        let new_p = Path::new(&args[2]);
        let mut emit_json = false;
        let mut html_out: Option<String> = None;
        let mut lang_arg: Option<String> = None;

        let mut i = 3;
        while i < args.len() {
            match args[i].as_str() {
                "--json" => emit_json = true,
                "--html" if i + 1 < args.len() => {
                    html_out = Some(args[i + 1].clone());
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

        let diff = match applook_core::diff_paths(old_p, new_p) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("对比失败: {e}");
                process::exit(1);
            }
        };

        if let Some(out) = html_out {
            let lang = applook_core::i18n::Lang::resolve(lang_arg.as_deref());
            let html = applook_core::diff::render_diff_html(&diff, None, lang);
            if let Err(e) = fs::write(&out, html) {
                eprintln!("写入 Diff HTML 失败: {e}");
                process::exit(1);
            }
            eprintln!("Diff HTML exported to: {out}");
        }

        if emit_json {
            println!("{}", serde_json::to_string_pretty(&diff).unwrap());
        } else {
            println!("Old: {} ({})", diff.old.file_name, diff.old.file_size_human);
            println!("New: {} ({})", diff.new.file_name, diff.new.file_size_human);
            println!(
                "Size Delta: {} ({:+.1}%)",
                diff.size_delta_human, diff.size_delta_percent
            );
            println!("Signing Changed: {}", diff.signing_changed);
            println!(
                "Permissions: +{} / -{}",
                diff.permissions_added.len(),
                diff.permissions_removed.len()
            );
            println!(
                "SDKs/Rules: +{} / -{}",
                diff.rules_added.len(),
                diff.rules_removed.len()
            );
            println!(
                "Native Libs: +{} / -{} / ~{}",
                diff.native_libs_added.len(),
                diff.native_libs_removed.len(),
                diff.native_libs_resized.len()
            );
        }
        return;
    }

    // 单包解析模式
    let path = Path::new(&args[0]);
    let mut emit_json = false;
    let mut html_out: Option<String> = None;
    let mut md_out: Option<String> = None;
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
            "--md" if i + 1 < args.len() => {
                md_out = Some(args[i + 1].clone());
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

    let lang = applook_core::i18n::Lang::resolve(lang_arg.as_deref());

    if let Some(out) = html_out {
        let html = applook_core::render::render_package_html_localized(&info, None, lang);
        if let Err(e) = fs::write(&out, html) {
            eprintln!("Failed to write HTML: {e}");
            process::exit(1);
        }
        eprintln!("HTML preview exported to: {out}");
    }

    if let Some(out) = md_out {
        let md = applook_core::diff::render_package_markdown(&info, lang);
        if let Err(e) = fs::write(&out, md) {
            eprintln!("Failed to write Markdown: {e}");
            process::exit(1);
        }
        eprintln!("Markdown report exported to: {out}");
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
