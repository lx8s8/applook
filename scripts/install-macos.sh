#!/usr/bin/env bash
# AppLook macOS 一键安装与 Quick Look 扩展启用脚本
#
# 在线一键安装最新版:
#   curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
#
# 安装指定版本或本地已下载包:
#   VERSION=v0.2.0 bash install-macos.sh
#   bash install-macos.sh --file ~/Downloads/AppLook-macOS-universal.zip
set -euo pipefail

REPO="${APPLOOK_REPO:-lx8s8/applook}"
VERSION="${VERSION:-latest}"
LOCAL_FILE=""
OPEN_AFTER=1

while [[ $# -gt 0 ]]; do
    case "$1" in
        --file|-f)
            LOCAL_FILE="${2:-}"
            shift 2
            ;;
        --version|-v)
            VERSION="${2:-latest}"
            shift 2
            ;;
        --no-open)
            OPEN_AFTER=0
            shift
            ;;
        *)
            echo "Unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

IS_ZH=0
if [[ "${LANG:-}" == zh* ]] || [[ "$(defaults read -g AppleLanguages 2>/dev/null | head -n 2 || true)" == *zh* ]]; then
    IS_ZH=1
fi

msg() {
    if [[ "$IS_ZH" == "1" ]]; then echo "$1"; else echo "$2"; fi
}

TMP_DIR="$(mktemp -d -t applook_install_XXXXXX)"
MOUNT_POINT=""
cleanup() {
    if [[ -n "$MOUNT_POINT" ]] && [[ -d "$MOUNT_POINT" ]]; then
        hdiutil detach "$MOUNT_POINT" -quiet 2>/dev/null || true
    fi
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

SRC_APP=""

if [[ -n "$LOCAL_FILE" ]]; then
    if [[ ! -e "$LOCAL_FILE" ]]; then
        msg "错误: 找不到本地文件 $LOCAL_FILE" "Error: local file not found: $LOCAL_FILE" >&2
        exit 1
    fi
    case "$LOCAL_FILE" in
        *.app)
            SRC_APP="$LOCAL_FILE"
            ;;
        *.zip)
            msg "==> 解压本地压缩包: $LOCAL_FILE" "==> Extracting local archive: $LOCAL_FILE"
            ditto -x -k "$LOCAL_FILE" "$TMP_DIR/unzipped"
            SRC_APP="$(find "$TMP_DIR/unzipped" -maxdepth 2 -name "AppLook.app" -type d | head -n 1)"
            ;;
        *.dmg)
            msg "==> 挂载本地 DMG: $LOCAL_FILE" "==> Mounting local DMG: $LOCAL_FILE"
            MOUNT_POINT="$TMP_DIR/mnt"
            mkdir -p "$MOUNT_POINT"
            hdiutil attach "$LOCAL_FILE" -nobrowse -quiet -mountpoint "$MOUNT_POINT"
            SRC_APP="$MOUNT_POINT/AppLook.app"
            ;;
        *)
            msg "错误: 仅支持 .app / .zip / .dmg 文件" "Error: expected .app, .zip, or .dmg" >&2
            exit 1
            ;;
    esac
else
    if [[ "$VERSION" == "latest" ]]; then
        URL="https://github.com/${REPO}/releases/latest/download/AppLook-macOS-universal.zip"
    else
        URL="https://github.com/${REPO}/releases/download/${VERSION}/AppLook-macOS-universal.zip"
    fi
    ZIP_PATH="$TMP_DIR/AppLook-macOS-universal.zip"
    msg "==> 正在从 GitHub Releases 下载 AppLook (${VERSION})..." "==> Downloading AppLook (${VERSION}) from GitHub Releases..."
    if ! curl -fL --progress-bar "$URL" -o "$ZIP_PATH"; then
        msg "下载失败！请检查是否已发布 GitHub Release，或用 --file 指定本地压缩包安装。" \
            "Download failed! Ensure a GitHub Release exists, or pass --file <path> for local install." >&2
        exit 1
    fi
    msg "==> 正在解压 AppLook.app..." "==> Extracting AppLook.app..."
    ditto -x -k "$ZIP_PATH" "$TMP_DIR/unzipped"
    SRC_APP="$(find "$TMP_DIR/unzipped" -maxdepth 2 -name "AppLook.app" -type d | head -n 1)"
fi

if [[ -z "$SRC_APP" ]] || [[ ! -d "$SRC_APP" ]]; then
    msg "错误: 未找到有效的 AppLook.app" "Error: AppLook.app not found in package" >&2
    exit 1
fi

DST_APP="/Applications/AppLook.app"
msg "==> 安装到 $DST_APP..." "==> Installing to $DST_APP..."
killall AppLook 2>/dev/null || true
rm -rf "$DST_APP"
cp -R "$SRC_APP" "$DST_APP"

msg "==> 清除下载隔离属性并注册 Quick Look 扩展..." "==> Removing quarantine attribute & registering Quick Look extensions..."
xattr -dr com.apple.quarantine "$DST_APP" 2>/dev/null || true
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister \
    -f -R -trusted "$DST_APP" || true
pluginkit -a "$DST_APP/Contents/PlugIns/AppLookPreview.appex" || true
pluginkit -a "$DST_APP/Contents/PlugIns/AppLookThumbnail.appex" || true
pluginkit -e use -i com.applook.AppLook.QLPreview || true
pluginkit -e use -i com.applook.AppLook.QLThumbnail || true

qlmanage -r >/dev/null 2>&1 || true
qlmanage -r cache >/dev/null 2>&1 || true

msg "✓ AppLook 安装完成！已在 RustyFiles 与 Finder 中启用空格预览与缩略图。" \
    "✓ AppLook installed! Quick Look preview & thumbnails are now active in RustyFiles and Finder."

if [[ "$OPEN_AFTER" == "1" ]]; then
    open "$DST_APP"
fi
