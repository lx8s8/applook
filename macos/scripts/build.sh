#!/usr/bin/env bash
# 一键编译 macOS 版 AppLook.app（含 QLPreview.appex 与 QLThumbnail.appex）
# 用法:
#   ./macos/scripts/build.sh              # 编译本机架构 (arm64 / x86_64)
#   UNIVERSAL=1 ./macos/scripts/build.sh  # 编译 Apple Silicon + Intel 通用包
set -euo pipefail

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

echo "==> [4/4] 完成！"
echo "产物路径: $APP_OUT"
echo "内嵌扩展:"
ls -1 "$APP_OUT/Contents/PlugIns"
echo ""
echo "安装方式:"
echo "  cp -R \"$APP_OUT\" /Applications/AppLook.app"
echo "  open /Applications/AppLook.app"
echo "  # 然后在「系统设置 › 通用 › 登录项与扩展 › 快速查看」勾选 AppLook Preview 与 AppLook Thumbnail"
