//! 通用安装包与游戏包规范重命名引擎（参考 Loopayeh/pkg-viewer）
//! - 支持模板占位符：`{title}` `{tid}` `{cid}` `{version}` `{region}` `{type}` `{console}` `{pkg}` `{code}` `{orig}`
//! - 支持单文件预览/执行、目录批量扫描（可选递归）、自动写入 JSONL 回滚日志与一键还原

use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;
use serde::{Deserialize, Serialize};

use crate::formats::game_ps::sanitize_filename_component;
use crate::model::PackageInfo;

/// 重命名计划条目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenamePlanItem {
    pub old_path: String,
    pub new_path: String,
    pub changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// 根据模板生成建议文件名（含原扩展名）；若 pattern 为 None，使用默认规范格式
pub fn format_package_filename(info: &PackageInfo, pattern: Option<&str>) -> Option<String> {
    let orig_path = Path::new(&info.file_path);
    let ext = orig_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    let orig_stem = orig_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&info.file_name);

    let title = sanitize_filename_component(info.app_name.as_deref().unwrap_or(orig_stem));
    let version = info
        .game
        .as_ref()
        .and_then(|g| g.content_version.as_deref())
        .or(info.version_name.as_deref())
        .unwrap_or("")
        .trim()
        .trim_start_matches('v')
        .trim_start_matches('V');
    let version_clean = sanitize_filename_component(version);

    let tid = info
        .game
        .as_ref()
        .and_then(|g| g.title_id.as_deref())
        .map(sanitize_filename_component)
        .unwrap_or_default();
    let cid = info
        .game
        .as_ref()
        .and_then(|g| g.content_id.as_deref())
        .map(sanitize_filename_component)
        .unwrap_or_default();
    let region = info
        .game
        .as_ref()
        .and_then(|g| g.region_short.as_deref().or(g.region.as_deref()))
        .map(sanitize_filename_component)
        .unwrap_or_default();
    let kind_type = info
        .game
        .as_ref()
        .and_then(|g| g.category.as_deref())
        .unwrap_or(&info.badge);
    let console = info
        .game
        .as_ref()
        .map(|g| g.console.as_str())
        .unwrap_or(&info.platform);
    let pkg = info
        .package_id
        .as_deref()
        .map(sanitize_filename_component)
        .unwrap_or_default();
    let code = info
        .version_code
        .as_deref()
        .map(sanitize_filename_component)
        .unwrap_or_default();

    let stem = if let Some(pat) = pattern.map(str::trim).filter(|s| !s.is_empty()) {
        let rendered = pat
            .replace("{title}", &title)
            .replace("{tid}", &tid)
            .replace("{cid}", &cid)
            .replace("{version}", &version_clean)
            .replace("{region}", &region)
            .replace("{type}", &sanitize_filename_component(kind_type))
            .replace("{console}", &sanitize_filename_component(console))
            .replace("{pkg}", &pkg)
            .replace("{code}", &code)
            .replace("{orig}", orig_stem);
        cleanup_rendered_stem(&rendered)
    } else if let Some(game) = &info.game {
        if let Some(suggested) = &game.suggested_filename {
            return Some(suggested.clone());
        }
        let mut parts = Vec::new();
        if !title.is_empty() {
            parts.push(title);
        }
        if !tid.is_empty() {
            parts.push(tid);
        }
        if !version_clean.is_empty() {
            parts.push(format!("v{version_clean}"));
        }
        if !region.is_empty() {
            parts.push(region);
        }
        parts.join(" - ")
    } else {
        // 移动/桌面应用包默认规范名：AppName - v1.2.3 (123).apk
        let mut parts = Vec::new();
        if !title.is_empty() {
            parts.push(title);
        }
        if !version_clean.is_empty() {
            if !code.is_empty() && code != version_clean {
                parts.push(format!("v{version_clean} ({code})"));
            } else {
                parts.push(format!("v{version_clean}"));
            }
        }
        parts.join(" - ")
    };

    if stem.is_empty() {
        return None;
    }
    Some(format!("{stem}{ext}"))
}

/// 清理模板渲染后的无扩展名主干（去除空括号与多余连字符）
fn cleanup_rendered_stem(s: &str) -> String {
    let cleaned = sanitize_filename_component(s);
    // 清理因缺失字段产生的空括号或孤立连字符
    let cleaned = cleaned
        .replace("[]", "")
        .replace("()", "")
        .replace("[ ]", "")
        .replace("( )", "");
    let parts: Vec<&str> = cleaned
        .split(" - ")
        .map(str::trim)
        .filter(|p| !p.is_empty() && *p != "v" && *p != "V")
        .collect();
    parts.join(" - ").trim_matches(|c| c == '-' || c == '_' || c == ' ').to_string()
}

/// 为单个包生成重命名计划
pub fn plan_single_rename(path: &Path, pattern: Option<&str>) -> Result<RenamePlanItem, String> {
    let info = crate::inspect_path(path)?;
    let Some(new_name) = format_package_filename(&info, pattern) else {
        return Ok(RenamePlanItem {
            old_path: path.display().to_string(),
            new_path: path.display().to_string(),
            changed: false,
            note: Some("无法从元数据生成有效文件名".to_string()),
        });
    };
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let candidate = parent.join(&new_name);
    let changed = candidate != path;
    Ok(RenamePlanItem {
        old_path: path.display().to_string(),
        new_path: candidate.display().to_string(),
        changed,
        note: None,
    })
}

/// 批量扫描目录内受支持的应用包与游戏包并生成重命名计划
pub fn plan_batch_rename(
    dir: &Path,
    recursive: bool,
    pattern: Option<&str>,
) -> Result<Vec<RenamePlanItem>, String> {
    if !dir.is_dir() {
        return Err(format!("目标不是有效目录: {}", dir.display()));
    }
    let mut files = Vec::new();
    collect_supported_files(dir, recursive, 0, &mut files);
    files.sort();

    let mut plan = Vec::new();
    for fp in files {
        match plan_single_rename(&fp, pattern) {
            Ok(item) => plan.push(item),
            Err(err) => plan.push(RenamePlanItem {
                old_path: fp.display().to_string(),
                new_path: fp.display().to_string(),
                changed: false,
                note: Some(err),
            }),
        }
    }
    Ok(plan)
}

/// 遍历目录收集所有受支持的应用包与游戏包文件路径（最深递归 8 层）
fn collect_supported_files(dir: &Path, recursive: bool, depth: u8, out: &mut Vec<PathBuf>) {
    if depth > 8 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for ent in rd.flatten() {
        let p = ent.path();
        if p.is_file() {
            if crate::is_supported_path(&p) {
                out.push(p);
            }
        } else if recursive && p.is_dir() {
            collect_supported_files(&p, true, depth + 1, out);
        }
    }
}

/// 应用重命名计划并可选写入回滚日志（避免覆盖已有同名文件）
pub fn apply_rename_plan(
    items: &[RenamePlanItem],
    log_dir: Option<&Path>,
) -> Result<(usize, Option<PathBuf>), String> {
    let mut applied: Vec<RenamePlanItem> = Vec::new();
    for it in items {
        if !it.changed {
            continue;
        }
        let src = Path::new(&it.old_path);
        let dst = Path::new(&it.new_path);
        if !src.exists() {
            continue;
        }
        if dst.exists() && src != dst {
            continue;
        }
        fs::rename(src, dst)
            .map_err(|e| format!("重命名失败 {} -> {}: {e}", src.display(), dst.display()))?;
        applied.push(it.clone());
    }

    let log_path = if !applied.is_empty() {
        if let Some(dir) = log_dir {
            let ts = Local::now().format("%Y%m%d_%H%M%S");
            let lp = dir.join(format!("applook_rename_{ts}.log"));
            let mut lines = String::new();
            for rec in &applied {
                if let Ok(line) = serde_json::to_string(rec) {
                    lines.push_str(&line);
                    lines.push('\n');
                }
            }
            if fs::write(&lp, lines).is_ok() {
                Some(lp)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    Ok((applied.len(), log_path))
}

/// 根据回滚日志还原原始文件名（dry_run=true 时仅预览不改盘）
pub fn revert_rename_log(log_path: &Path, dry_run: bool) -> Result<Vec<RenamePlanItem>, String> {
    let content =
        fs::read_to_string(log_path).map_err(|e| format!("读取回滚日志失败: {e}"))?;
    let mut records: Vec<RenamePlanItem> = Vec::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Ok(rec) = serde_json::from_str::<RenamePlanItem>(line) {
            records.push(rec);
        }
    }
    records.reverse();

    let mut result = Vec::new();
    for rec in records {
        let cur = Path::new(&rec.new_path);
        let orig = Path::new(&rec.old_path);
        let can_revert = cur.exists() && !orig.exists();
        if !dry_run && can_revert {
            fs::rename(cur, orig)
                .map_err(|e| format!("还原失败 {} -> {}: {e}", cur.display(), orig.display()))?;
        }
        result.push(RenamePlanItem {
            old_path: rec.new_path,
            new_path: rec.old_path,
            changed: can_revert,
            note: if can_revert {
                None
            } else {
                Some("目标文件不存在或原路径已被占用".to_string())
            },
        });
    }
    Ok(result)
}
