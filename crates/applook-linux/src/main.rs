//! applook-linux：Linux 统一入口，兼具 freedesktop 缩略图生成器与轻量本地回环桌面预览工作台

mod server;
mod thumbnailer;

use std::env;
use std::fs;
use std::path::Path;
use std::process;

use server::PreviewOptions;

fn main() {
    let raw_args: Vec<String> = env::args().collect();
    let argv0 = raw_args.first().map(String::as_str).unwrap_or("applook-linux");
    let args = if raw_args.len() > 1 {
        &raw_args[1..]
    } else {
        &[]
    };

    // 当以 `applook-thumbnailer` 软链调用时，默认按 freedesktop 规范接收 `<in> <out> [size]`
    let invoked_as_thumbnailer = Path::new(argv0)
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase().contains("thumbnailer"))
        .unwrap_or(false);

    if invoked_as_thumbnailer && !args.is_empty() && !args[0].starts_with('-') {
        run_thumbnail_args(args);
        return;
    }

    if args.is_empty() || args[0] == "-h" || args[0] == "--help" {
        print_usage();
        process::exit(if args.is_empty() { 1 } else { 0 });
    }

    if args[0] == "-V" || args[0] == "--version" {
        println!("applook-linux {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    if args[0] == "--thumbnail" || args[0] == "-t" {
        run_thumbnail_args(&args[1..]);
        return;
    }

    if args[0] == "--precache-switch" {
        if args.len() < 2 {
            eprintln!("Usage: applook-linux --precache-switch <dir>");
            process::exit(2);
        }
        let dir = thumbnailer::decode_input_uri(&args[1]);
        if !dir.is_dir() {
            eprintln!("目录不存在: {}", dir.display());
            process::exit(1);
        }
        let report = applook_core::switch_cache::precache_switch_directory(&dir);
        println!(
            "已预缓存 {}/{} 款 Switch 游戏封面（扫描 {} 个文件）",
            report.cached_count, report.matched_titles, report.total_files
        );
        return;
    }

    if args[0] == "--import-prod-keys" {
        if args.len() < 2 {
            eprintln!("Usage: applook-linux --import-prod-keys <prod.keys>");
            process::exit(2);
        }
        let src = thumbnailer::decode_input_uri(&args[1]);
        match applook_core::formats::game_switch::import_prod_keys(&src) {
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

    let mut diff_mode = false;
    let mut dump_html: Option<String> = None;
    let mut lang: Option<String> = None;
    let mut port: u16 = 0;
    let mut open_window = true;
    let mut idle_timeout_secs: u64 = 1800;
    let mut positional: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--diff" => diff_mode = true,
            "--preview" => {}
            "--no-open" => open_window = false,
            "--lang" if i + 1 < args.len() => {
                lang = Some(args[i + 1].clone());
                i += 1;
            }
            "--port" if i + 1 < args.len() => {
                match args[i + 1].parse::<u16>() {
                    Ok(p) => port = p,
                    Err(_) => {
                        eprintln!("无效端口号: {}", args[i + 1]);
                        process::exit(2);
                    }
                }
                i += 1;
            }
            "--idle-timeout" if i + 1 < args.len() => {
                match args[i + 1].parse::<u64>() {
                    Ok(s) => idle_timeout_secs = s,
                    Err(_) => {
                        eprintln!("无效空闲超时秒数: {}", args[i + 1]);
                        process::exit(2);
                    }
                }
                i += 1;
            }
            "--dump-html" if i + 1 < args.len() => {
                dump_html = Some(args[i + 1].clone());
                i += 1;
            }
            other if other.starts_with('-') => {
                eprintln!("未知参数: {other}");
                print_usage();
                process::exit(2);
            }
            val => positional.push(val.to_string()),
        }
        i += 1;
    }

    if positional.is_empty() {
        print_usage();
        process::exit(2);
    }

    let decoded_paths: Vec<_> = positional
        .iter()
        .map(|s| thumbnailer::decode_input_uri(s))
        .collect();

    if let Some(out_html) = dump_html {
        let rendered = if diff_mode || decoded_paths.len() >= 2 {
            if decoded_paths.len() < 2 {
                eprintln!("--diff 需要两个包路径");
                process::exit(2);
            }
            applook_core::render_diff_html_for_paths_with_lang(
                &decoded_paths[0],
                &decoded_paths[1],
                None,
                lang.as_deref(),
            )
        } else {
            applook_core::render_html_for_path_with_lang(&decoded_paths[0], None, lang.as_deref())
        };
        match rendered {
            Ok(html) => {
                if let Err(e) = fs::write(&out_html, html) {
                    eprintln!("写入 HTML 失败: {e}");
                    process::exit(1);
                }
                println!("HTML preview written to {out_html}");
            }
            Err(e) => {
                eprintln!("生成 HTML 失败: {e}");
                process::exit(1);
            }
        }
        return;
    }

    let opts = PreviewOptions {
        lang,
        port,
        open_window,
        idle_timeout_secs,
    };

    let running = if diff_mode || decoded_paths.len() >= 2 {
        if decoded_paths.len() < 2 {
            eprintln!("--diff 模式需要提供旧包与新包两个路径");
            process::exit(2);
        }
        server::start_diff_server(&decoded_paths[0], &decoded_paths[1], &opts)
    } else {
        server::start_single_server(&decoded_paths[0], &opts)
    };

    match running {
        Ok(srv) => {
            println!("AppLook preview: {}", srv.url);
            srv.wait();
        }
        Err(e) => {
            eprintln!("启动预览工作台失败: {e}");
            process::exit(1);
        }
    }
}

/// 处理缩略图子命令参数：`<input_uri_or_path> <output_png> [size]`
fn run_thumbnail_args(args: &[String]) {
    if args.len() < 2 {
        eprintln!("Usage: applook-thumbnailer <input_uri_or_path> <output_png> [size]");
        process::exit(2);
    }
    let size = args
        .get(2)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(256);
    if let Err(e) = thumbnailer::generate_thumbnail(&args[0], Path::new(&args[1]), size) {
        eprintln!("{e}");
        process::exit(1);
    }
}

/// 打印命令行用法说明
fn print_usage() {
    eprintln!(
        "AppLook Linux v{}\n\n\
         Usage:\n  \
           applook-linux <package_path> [--lang <locale>] [--port <port>] [--no-open]\n  \
           applook-linux --diff <old_pkg> <new_pkg> [--lang <locale>] [--no-open]\n  \
           applook-linux --thumbnail <input_uri_or_path> <output.png> [size]\n  \
           applook-linux --precache-switch <dir>\n  \
           applook-linux --import-prod-keys <prod.keys>\n  \
           applook-linux <package_path> --dump-html <out.html> [--lang <locale>]\n  \
           applook-thumbnailer <input_uri_or_path> <output.png> [size]",
        env!("CARGO_PKG_VERSION")
    );
}
