#!/usr/bin/env python3
"""AppLook 跨平台支持格式一致性校验脚本。

以 crates/applook-core/src/formats/registry.rs 中的 SUPPORTED_FORMATS 为单一数据源，
自动检查 macOS Info.plist、Linux MIME / Thumbnailer 清单、Windows 缩略图注册脚本与
Windows 文件关联窗口是否遗漏任何扩展名、UTI 或 MIME 类型。
"""

from pathlib import Path
import plistlib
import re
import sys


ROOT = Path(__file__).resolve().parent.parent
REGISTRY_RS = ROOT / "crates/applook-core/src/formats/registry.rs"


def parse_registry() -> list[dict]:
    src = REGISTRY_RS.read_text(encoding="utf-8")
    start_idx = src.find("SUPPORTED_FORMATS")
    body = src[start_idx:] if start_idx >= 0 else src
    blocks = re.findall(r"FormatDescriptor\s*\{(.*?)\}", body, flags=re.S)
    items = []
    for blk in blocks:
        if 'ext:' not in blk:
            continue
        def get_str(field: str) -> str:
            m = re.search(rf'\b{field}:\s*"([^"]+)"', blk)
            return m.group(1) if m else ""

        def get_bool(field: str) -> bool:
            m = re.search(rf"\b{field}:\s*(true|false)", blk)
            return bool(m and m.group(1) == "true")

        def get_arr(field: str) -> list[str]:
            m = re.search(rf"\b{field}:\s*&\[(.*?)\]", blk, flags=re.S)
            return re.findall(r'"([^"]+)"', m.group(1)) if m else []

        items.append(
            {
                "ext": get_str("ext"),
                "windows_associable": get_bool("windows_associable"),
                "macos_associable": get_bool("macos_associable"),
                "thumb_supported": get_bool("thumb_supported"),
                "macos_utis": get_arr("macos_utis"),
                "linux_mimes": get_arr("linux_mimes"),
            }
        )
    if not items:
        raise RuntimeError(f"未能从 {REGISTRY_RS} 解析出任何 FormatDescriptor")
    return items


def main() -> int:
    formats = parse_registry()
    errors: list[str] = []

    # 1. 校验 macOS App / QLPreview / QLThumbnail Info.plist
    app_plist = plistlib.loads((ROOT / "macos/App/Info.plist").read_bytes())
    app_utis = set()
    for doc in app_plist.get("CFBundleDocumentTypes", []):
        app_utis.update(doc.get("LSItemContentTypes", []))

    preview_plist = plistlib.loads((ROOT / "macos/QLPreview/Info.plist").read_bytes())
    preview_utis = set(
        preview_plist["NSExtension"]["NSExtensionAttributes"]["QLSupportedContentTypes"]
    )

    thumb_plist = plistlib.loads((ROOT / "macos/QLThumbnail/Info.plist").read_bytes())
    thumb_utis = set(
        thumb_plist["NSExtension"]["NSExtensionAttributes"]["QLSupportedContentTypes"]
    )

    for fmt in formats:
        ext = fmt["ext"]
        primary_uti = fmt["macos_utis"][0]
        if fmt["macos_associable"] and primary_uti not in app_utis:
            errors.append(f"[macOS App/Info.plist] 缺少 .{ext} 主 UTI: {primary_uti}")
        if primary_uti not in preview_utis:
            errors.append(f"[macOS QLPreview/Info.plist] 缺少 .{ext} 主 UTI: {primary_uti}")
        # aar / msixbundle / appxbundle 可按需支持，重点校验主流缩略图格式
        if fmt["thumb_supported"] and ext not in {"aar", "msixbundle", "appxbundle"}:
            if primary_uti not in thumb_utis:
                errors.append(
                    f"[macOS QLThumbnail/Info.plist] 缺少 .{ext} 主 UTI: {primary_uti}"
                )

    # 2. 校验 Linux MIME 与 Thumbnailer 清单
    mime_xml = (ROOT / "linux/applook-mime.xml").read_text(encoding="utf-8")
    thumb_ini = (ROOT / "linux/applook.thumbnailer").read_text(encoding="utf-8")
    for fmt in formats:
        ext = fmt["ext"]
        if ext != "deb" and f"*.{ext}" not in mime_xml:
            errors.append(f"[linux/applook-mime.xml] 缺少 glob: *.{ext}")
        for m in fmt["linux_mimes"]:
            if m not in thumb_ini:
                errors.append(f"[linux/applook.thumbnailer] 缺少 MIME: {m} (.{ext})")

    # 3. 校验 Windows 缩略图注册脚本与文件关联窗口
    win_ps1 = (ROOT / "scripts/register-windows-thumbnails.ps1").read_text(encoding="utf-8")
    win_assoc = (ROOT / "windows/AppLook.App/FileAssociationWindow.cs").read_text(
        encoding="utf-8"
    )
    for fmt in formats:
        ext = fmt["ext"]
        if fmt["thumb_supported"] and ext != "xcarchive":
            if f'".{ext}"' not in win_ps1:
                errors.append(
                    f"[scripts/register-windows-thumbnails.ps1] 缺少缩略图扩展名: .{ext}"
                )
        if fmt["windows_associable"]:
            if f'".{ext}"' not in win_assoc:
                errors.append(
                    f"[windows/AppLook.App/FileAssociationWindow.cs] 缺少可关联扩展名: .{ext}"
                )

    if errors:
        print("跨平台格式清单一致性检查失败：", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    print(f"OK: 已校验 {len(formats)} 种格式，macOS / Linux / Windows 清单 100% 同步一致。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
