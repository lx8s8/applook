#!/usr/bin/env bash
# 一键编译 macOS 版 AppLook.app（含 QLPreview.appex 与 QLThumbnail.appex）
# 用法:
#   ./macos/scripts/build.sh              # 编译本机架构 (arm64 / x86_64)
#   ./macos/scripts/build.sh --install    # 编译并直接安装到 /Applications/AppLook.app 且注册启用扩展
#   UNIVERSAL=1 ./macos/scripts/build.sh  # 编译 Apple Silicon + Intel 通用包
set -euo pipefail

INSTALL_AFTER=0
for arg in "$@"; do
    case "$arg" in
        --install) INSTALL_AFTER=1 ;;
    esac
done

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
MACOS_DIR="$ROOT_DIR/macos"
RUST_LIB_DIR="$MACOS_DIR/build/rust-lib"
BUILD_DIR="$MACOS_DIR/build/DerivedData"

mkdir -p "$RUST_LIB_DIR"

echo "==> [1/4] 编译 Rust 核心静态库 (applook-core)"
cd "$ROOT_DIR"
if [[ "${UNIVERSAL:-0}" == "1" ]]; then
    cargo build --release -p applook-core --target aarch64-apple-darwin
    cargo build --release -p applook-core --target x86_64-apple-darwin
    lipo -create \
        "$ROOT_DIR/target/aarch64-apple-darwin/release/libapplook_core.a" \
        "$ROOT_DIR/target/x86_64-apple-darwin/release/libapplook_core.a" \
        -output "$RUST_LIB_DIR/libapplook_core.a"
    ARCH_ARGS=(ARCHS="arm64 x86_64" ONLY_ACTIVE_ARCH=NO)
else
    cargo build --release -p applook-core
    cp "$ROOT_DIR/target/release/libapplook_core.a" "$RUST_LIB_DIR/libapplook_core.a"
    HOST_ARCH="$(uname -m)"
    ARCH_ARGS=(ARCHS="$HOST_ARCH" ONLY_ACTIVE_ARCH=YES)
fi

echo "==> [2/4] 使用 XcodeGen 生成 AppLook.xcodeproj"
cd "$MACOS_DIR"
xcodegen generate --spec project.yml

echo "==> [3/4] 使用 xcodebuild 构建 AppLook.app 及 Quick Look 扩展"
xcodebuild \
    -project AppLook.xcodeproj \
    -scheme AppLook \
    -configuration Release \
    -derivedDataPath "$BUILD_DIR" \
    "${ARCH_ARGS[@]}" \
    CODE_SIGN_IDENTITY="-" \
    CODE_SIGNING_REQUIRED=YES \
    CODE_SIGNING_ALLOWED=YES \
    build

APP_OUT="$MACOS_DIR/build/AppLook.app"
rm -rf "$APP_OUT"
cp -R "$BUILD_DIR/Build/Products/Release/AppLook.app" "$APP_OUT"

echo "==> [4/4] 校验内嵌扩展 Info.plist 与沙箱签名"
PREVIEW_PLIST="$APP_OUT/Contents/PlugIns/AppLookPreview.appex/Contents/Info.plist"
THUMB_PLIST="$APP_OUT/Contents/PlugIns/AppLookThumbnail.appex/Contents/Info.plist"
if ! plutil -p "$PREVIEW_PLIST" | grep -q "com.apple.quicklook.preview"; then
    echo "错误: AppLookPreview.appex 缺少 NSExtensionPointIdentifier！" >&2
    exit 1
fi
if ! plutil -p "$THUMB_PLIST" | grep -q "com.apple.quicklook.thumbnail"; then
    echo "错误: AppLookThumbnail.appex 缺少 NSExtensionPointIdentifier！" >&2
    exit 1
fi
if ! codesign -d --entitlements - "$APP_OUT/Contents/PlugIns/AppLookPreview.appex" 2>&1 | grep -q "com.apple.security.app-sandbox"; then
    echo "错误: AppLookPreview.appex 缺少 app-sandbox 权限！" >&2
    exit 1
fi

echo "构建校验通过: $APP_OUT"

if [[ "$INSTALL_AFTER" == "1" ]]; then
    echo "==> 安装到 /Applications/AppLook.app 并注册 Quick Look 扩展"
    # 若旧版 AppLook 正在运行则先退出，避免替换覆盖冲突
    killall AppLook 2>/dev/null || true
    # 注销编译目录的临时副本，避免系统设置里出现重复扩展条目
    pluginkit -r "$BUILD_DIR/Build/Products/Release/AppLook.app/Contents/PlugIns/AppLookPreview.appex" 2>/dev/null || true
    pluginkit -r "$BUILD_DIR/Build/Products/Release/AppLook.app/Contents/PlugIns/AppLookThumbnail.appex" 2>/dev/null || true
    rm -rf /Applications/AppLook.app
    cp -R "$APP_OUT" /Applications/AppLook.app
    xattr -dr com.apple.quarantine /Applications/AppLook.app 2>/dev/null || true
    /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister \
        -f -R -trusted /Applications/AppLook.app
    pluginkit -a /Applications/AppLook.app/Contents/PlugIns/AppLookPreview.appex || true
    pluginkit -a /Applications/AppLook.app/Contents/PlugIns/AppLookThumbnail.appex || true
    pluginkit -e use -i com.applook.AppLook.QLPreview || true
    pluginkit -e use -i com.applook.AppLook.QLThumbnail || true
    qlmanage -r && qlmanage -r cache
    echo "已安装并启用扩展！"
    pluginkit -m -A -D -v -i com.applook.AppLook.QLPreview || true
    pluginkit -m -A -D -v -i com.applook.AppLook.QLThumbnail || true
else
    echo ""
    echo "安装方式:"
    echo "  ./macos/scripts/build.sh --install"
    echo "  # 或手动:"
    echo "  rm -rf /Applications/AppLook.app && cp -R \"$APP_OUT\" /Applications/AppLook.app && open /Applications/AppLook.app"
fi
