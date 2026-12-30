#!/usr/bin/env bash
# 生成 macOS 发行版 DMG 镜像（内含 AppLook.app、/Applications 快捷方式与双击一键安装启用扩展脚本）
# 用法:
#   ./macos/scripts/create-dmg.sh [AppLook.app路径] [输出DMG路径]
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
APP_PATH="${1:-$ROOT_DIR/macos/build/AppLook.app}"
OUT_DMG="${2:-$ROOT_DIR/macos/build/AppLook-macOS-universal.dmg}"

if [[ ! -d "$APP_PATH" ]]; then
    echo "错误: 找不到 $APP_PATH，请先执行 ./macos/scripts/build.sh" >&2
    exit 1
fi

STAGING="$(mktemp -d -t applook_dmg_XXXXXX)"
trap 'rm -rf "$STAGING"' EXIT

echo "==> 准备 DMG 内容目录: $STAGING"
cp -R "$APP_PATH" "$STAGING/AppLook.app"
ln -s /Applications "$STAGING/Applications"

# 写入双击即可一键安装、去隔离、注册启用 Quick Look 双扩展的引导脚本
cat > "$STAGING/Install & Enable Quick Look.command" <<'CMD'
#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
SRC_APP="$SCRIPT_DIR/AppLook.app"
DST_APP="/Applications/AppLook.app"

echo "=================================================="
echo "  AppLook Installer / AppLook 一键安装与扩展启用"
echo "=================================================="
echo ""

if [[ ! -d "$SRC_APP" ]]; then
    echo "[Error] AppLook.app not found next to this script."
    echo "[错误] 未在当前镜像目录中找到 AppLook.app。"
    read -r -p "Press Enter to exit / 按回车键退出..."
    exit 1
fi

echo "[1/4] Copying AppLook.app to /Applications..."
echo "      正在复制 AppLook.app 到 /Applications..."
killall AppLook 2>/dev/null || true
rm -rf "$DST_APP"
cp -R "$SRC_APP" "$DST_APP"

echo "[2/4] Removing macOS quarantine attribute..."
echo "      正在移除下载隔离属性 (com.apple.quarantine)..."
xattr -dr com.apple.quarantine "$DST_APP" 2>/dev/null || true

echo "[3/4] Registering and enabling Quick Look extensions..."
echo "      正在注册并启用 Quick Look 预览与缩略图扩展..."
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister \
    -f -R -trusted "$DST_APP" || true
pluginkit -a "$DST_APP/Contents/PlugIns/AppLookPreview.appex" || true
pluginkit -a "$DST_APP/Contents/PlugIns/AppLookThumbnail.appex" || true
pluginkit -e use -i com.applook.AppLook.QLPreview || true
pluginkit -e use -i com.applook.AppLook.QLThumbnail || true

echo "[4/4] Resetting Quick Look thumbnail cache..."
echo "      正在刷新系统 Quick Look 缩略图缓存..."
qlmanage -r >/dev/null 2>&1 || true
qlmanage -r cache >/dev/null 2>&1 || true

echo ""
echo "✓ Installation complete! Opening AppLook..."
echo "✓ 安装完成！已自动启用扩展，正在打开 AppLook..."
open "$DST_APP"
echo ""
read -r -p "Press Enter to close this window / 按回车键关闭窗口..."
CMD
chmod +x "$STAGING/Install & Enable Quick Look.command"

mkdir -p "$(dirname "$OUT_DMG")"
rm -f "$OUT_DMG"

echo "==> 使用 hdiutil 生成压缩 DMG: $OUT_DMG"
hdiutil create \
    -volname "AppLook" \
    -srcfolder "$STAGING" \
    -ov \
    -format UDZO \
    "$OUT_DMG"

echo "✓ DMG 打包完成: $OUT_DMG ($(du -h "$OUT_DMG" | awk '{print $1}'))"
