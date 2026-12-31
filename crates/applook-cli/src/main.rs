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
             applook-cli --diff <old_pkg> <new_pkg> [--json] [--html <out.html>] [--lang <locale>]\n  \
             applook-cli --batch-rename <dir_or_file> [--recursive] [--pattern <tpl>] [--log-dir <dir>] [--no-log] [--apply]\n  \
             applook-cli --revert <applook_rename_*.json> [--apply]\n  \
             applook-cli --precache-switch <dir>\n  \
             applook-cli --import-prod-keys <prod.keys>"
        );
        process::exit(1);
    }

    // 校验并导入 Switch prod.keys
    if args[0] == "--import-prod-keys" {
        if args.len() < 2 {
            eprintln!("Usage: applook-cli --import-prod-keys <prod.keys>");
            process::exit(2);
        }
        match applook_core::formats::game_switch::import_prod_keys(Path::new(&args[1])) {
            Ok(st) => {
                println!(
                    "已校验并导入 prod.keys（{} 组应用密钥）→ {}",
                    st.app_key_count,
                    st.path.unwrap_or_default()
                );
            }
            Err(e) => {
                eprintln!("导入 prod.keys 失败: {e}");
                process::exit(1);
            }
        }
        return;
    }

    // 批量预缓存 Switch 封面与图集
    if args[0] == "--precache-switch" {
        if args.len() < 2 {
            eprintln!("Usage: applook-cli --precache-switch <dir>");
            process::exit(2);
        }
        let dir = Path::new(&args[1]);
        if !dir.is_dir() {
            eprintln!("目录不存在: {}", dir.display());
            process::exit(1);
        }
        let report = applook_core::switch_cache::precache_switch_directory(dir);
        println!(
            "已预缓存 {}/{} 款 Switch 游戏封面（扫描 {} 个文件）",
            report.cached_count, report.matched_titles, report.total_files
        );
        return;
    }

    // 批量 / 单文件重命名模式（默认 Dry-run，传 --apply 执行并写入标准 JSON 历史记录）
    if args[0] == "--batch-rename" || args[0] == "--rename" {
        if args.len() < 2 {
            eprintln!("Usage: applook-cli --batch-rename <dir_or_file> [--recursive] [--pattern <tpl>] [--log-dir <dir>] [--no-log] [--apply]");
            process::exit(2);
        }
        let target = Path::new(&args[1]);
        let mut recursive = false;
        let mut apply = false;
        let mut no_log = false;
        let mut custom_log_dir: Option<String> = None;
        let mut pattern: Option<String> = None;
        let mut i = 2;
        while i < args.len() {
            match args[i].as_str() {
                "--recursive" | "-r" => recursive = true,
                "--apply" => apply = true,
                "--no-log" => no_log = true,
                "--log-dir" if i + 1 < args.len() => {
                    custom_log_dir = Some(args[i + 1].clone());
                    i += 1;
                }
                "--pattern" | "--name-pattern" if i + 1 < args.len() => {
                    pattern = Some(args[i + 1].clone());
                    i += 1;
                }
                other => {
                    eprintln!("Unknown option: {other}");
                    process::exit(2);
                }
            }
            i += 1;
        }
        let plan = if target.is_dir() {
            applook_core::rename::plan_batch_rename(target, recursive, pattern.as_deref())
        } else {
            applook_core::rename::plan_single_rename(target, pattern.as_deref()).map(|x| vec![x])
        };
        let plan = match plan {
            Ok(p) => p,
            Err(e) => {
                eprintln!("生成重命名计划失败: {e}");
                process::exit(1);
            }
        };
        for item in &plan {
            let old_n = Path::new(&item.old_path)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| item.old_path.clone());
            let new_n = Path::new(&item.new_path)
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| item.new_path.clone());
            if item.changed {
                println!("[RENAME] {old_n}  ->  {new_n}");
            } else {
                println!("[SKIP]   {old_n} ({})", item.note.as_deref().unwrap_or("unchanged"));
            }
        }
        if apply {
            let log_dir_owned = if no_log {
                None
            } else if let Some(d) = custom_log_dir {
                Some(std::path::PathBuf::from(d))
            } else {
                applook_core::rename::default_history_dir()
            };
            match applook_core::rename::apply_rename_plan(&plan, log_dir_owned.as_deref()) {
                Ok((cnt, log_p)) => {
                    println!("已重命名 {cnt} 个文件。");
                    if let Some(lp) = log_p {
                        println!("撤销记录已保存: {}", lp.display());
                    }
                }
                Err(e) => {
                    eprintln!("重命名失败: {e}");
                    process::exit(1);
                }
            }
        } else {
            println!("(Dry-run 预览模式，未修改文件；附加 --apply 以执行重命名)");
        }
        return;
    }

    // 还原重命名记录模式
    if args[0] == "--revert" {
        if args.len() < 2 {
            eprintln!("Usage: applook-cli --revert <applook_rename_*.json> [--apply]");
            process::exit(2);
        }
        let log_path = Path::new(&args[1]);
        let apply = args.iter().skip(2).any(|a| a == "--apply");
        match applook_core::rename::revert_rename_log(log_path, !apply) {
            Ok(items) => {
                for it in &items {
                    println!(
                        "[{}] {} -> {}",
                        if it.changed { "REVERT" } else { "SKIP" },
                        it.old_path,
                        it.new_path
                    );
                }
                if !apply {
                    println!("(Dry-run 预览模式；附加 --apply 执行还原)");
                }
            }
            Err(e) => {
                eprintln!("回滚失败: {e}");
                process::exit(1);
            }
        }
        return;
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
            match serde_json::to_string_pretty(&diff) {
                Ok(json) => println!("{json}"),
                Err(e) => {
                    eprintln!("序列化 Diff JSON 失败: {e}");
                    process::exit(1);
                }
            }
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
        match serde_json::to_string_pretty(&info) {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("序列化 JSON 失败: {e}");
                process::exit(1);
            }
        }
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
        if let Some(g) = &info.game {
            println!("游戏平台: {} ({})", g.console, g.container.as_deref().unwrap_or("-"));
            if let Some(tid) = &g.title_id {
                println!("Title ID: {tid}");
            }
            if let Some(cid) = &g.content_id {
                println!("Content ID: {cid}");
            }
            if let Some(reg) = &g.region {
                println!("区服: {reg}");
            }
            if let Some(dist) = &g.distribution {
                println!("签发/类型: {dist}");
            }
            if let Some(tr) = &g.trophies {
                println!("奖杯: {} (P:{} G:{} S:{} B:{})", tr.total, tr.platinum, tr.gold, tr.silver, tr.bronze);
            }
            if let Some(sug) = &g.suggested_filename {
                println!("建议规范命名: {sug}");
            }
        }
    }
}
