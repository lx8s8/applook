#!/usr/bin/env bash
# AppLook Linux 免 root 一键安装 / 源码安装 / 卸载脚本
# 兼容 GNOME (Nautilus) / KDE (Dolphin) / XFCE (Thunar) / Cinnamon (Nemo) / RustyFiles
#
# 在线一键安装最新版:
#   curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
#
# 离线包 / 源码 / 卸载示例:
#   bash scripts/install-linux.sh --file ~/Downloads/AppLook-Linux-x86_64.tar.gz
#   bash scripts/install-linux.sh --from-source
#   bash scripts/install-linux.sh --uninstall
set -euo pipefail

REPO="${APPLOOK_REPO:-lx8s8/applook}"
VERSION="${VERSION:-latest}"
PREFIX="${PREFIX:-$HOME/.local}"
LOCAL_FILE=""
FROM_SOURCE=0
UNINSTALL=0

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
        --prefix)
            PREFIX="${2:-$HOME/.local}"
            shift 2
            ;;
        --from-source)
            FROM_SOURCE=1
            shift
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        -h|--help)
            cat <<'EOF'
Usage: install-linux.sh [options]
  --file, -f <tar.gz>   Install offline from a local AppLook-Linux-*.tar.gz archive
  --from-source         Build and install locally using cargo in this repository
  --version, -v <tag>   Install a specific GitHub Release tag (default: latest)
  --prefix <dir>        Install prefix (default: ~/.local)
  --uninstall           Remove AppLook binaries, MIME types, thumbnailer, and desktop entries
EOF
            exit 0
            ;;
        *)
            echo "Unknown argument: $1" >&2
            exit 2
            ;;
    esac
done

IS_ZH=0
if [[ "${LANG:-}" == zh* ]] || [[ "${LC_ALL:-}" == zh* ]] || [[ "${LC_MESSAGES:-}" == zh* ]]; then
    IS_ZH=1
fi

msg() {
    if [[ "$IS_ZH" == "1" ]]; then echo "$1"; else echo "$2"; fi
}

# 将相对前缀转为绝对路径，确保 freedesktop .thumbnailer 的 Exec 字段不含 ~ 或相对路径
mkdir -p "$PREFIX"
PREFIX="$(cd "$PREFIX" && pwd)"
BIN_DIR="$PREFIX/bin"
DATA_DIR="${XDG_DATA_HOME:-$PREFIX/share}"
MIME_DIR="$DATA_DIR/mime/packages"
THUMB_DIR="$DATA_DIR/thumbnailers"
APP_DIR="$DATA_DIR/applications"
ICON_DIR="$DATA_DIR/icons/hicolor/256x256/apps"
KDE_MENU_DIR="$DATA_DIR/kio/servicemenus"

refresh_desktop_caches() {
    if command -v update-mime-database >/dev/null 2>&1 && [[ -d "$DATA_DIR/mime" ]]; then
        update-mime-database "$DATA_DIR/mime" >/dev/null 2>&1 || true
    fi
    if command -v update-desktop-database >/dev/null 2>&1 && [[ -d "$APP_DIR" ]]; then
        update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1 && [[ -d "$DATA_DIR/icons/hicolor" ]]; then
        gtk-update-icon-cache -f -t "$DATA_DIR/icons/hicolor" >/dev/null 2>&1 || true
    fi
    if command -v kbuildsycoca6 >/dev/null 2>&1; then
        kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
    elif command -v kbuildsycoca5 >/dev/null 2>&1; then
        kbuildsycoca5 --noincremental >/dev/null 2>&1 || true
    fi
    # 清理旧失败缩略图缓存，避免文件管理器跳过新注册的 AppLook 缩略图器
    local cache_home="${XDG_CACHE_HOME:-$HOME/.cache}"
    if [[ -d "$cache_home/thumbnails/fail" ]]; then
        rm -rf "$cache_home/thumbnails/fail"/* 2>/dev/null || true
    fi
}

if [[ "$UNINSTALL" == "1" ]]; then
    msg "==> 正在卸载 AppLook Linux..." "==> Uninstalling AppLook Linux..."
    rm -f \
        "$BIN_DIR/applook-linux" \
        "$BIN_DIR/applook-thumbnailer" \
        "$BIN_DIR/applook-cli" \
        "$MIME_DIR/applook-mime.xml" \
        "$THUMB_DIR/applook.thumbnailer" \
        "$APP_DIR/applook.desktop" \
        "$KDE_MENU_DIR/applook-dolphin.desktop" \
        "$ICON_DIR/applook.png"
    refresh_desktop_caches
    msg "✓ AppLook Linux 已完整卸载" "✓ AppLook Linux has been uninstalled"
    exit 0
fi

TMP_DIR="$(mktemp -d -t applook_linux_install_XXXXXX)"
cleanup() {
    rm -rf "$TMP_DIR"
}
trap cleanup EXIT

SRC_ROOT=""

if [[ "$FROM_SOURCE" == "1" ]]; then
    SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
    REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
    if [[ ! -f "$REPO_ROOT/Cargo.toml" ]] || [[ ! -d "$REPO_ROOT/crates/applook-linux" ]]; then
        msg "错误: 请在 AppLook 仓库目录内运行 --from-source" \
            "Error: --from-source must be run inside the AppLook repository" >&2
        exit 1
    fi
    if ! command -v cargo >/dev/null 2>&1; then
        msg "错误: 未检测到 Rust cargo 工具链" "Error: Rust cargo toolchain not found" >&2
        exit 1
    fi
    msg "==> 正在从源码编译 applook-linux 与 applook-cli..." "==> Building applook-linux and applook-cli from source..."
    (cd "$REPO_ROOT" && cargo build --release -p applook-linux -p applook-cli)
    SRC_ROOT="$TMP_DIR/staging"
    mkdir -p "$SRC_ROOT/bin" "$SRC_ROOT/linux" "$SRC_ROOT/assets"
    cp "$REPO_ROOT/target/release/applook-linux" "$SRC_ROOT/bin/"
    cp "$REPO_ROOT/target/release/applook-cli" "$SRC_ROOT/bin/"
    cp "$REPO_ROOT"/linux/* "$SRC_ROOT/linux/"
    if [[ -f "$REPO_ROOT/assets/applook-icon.png" ]]; then
        cp "$REPO_ROOT/assets/applook-icon.png" "$SRC_ROOT/assets/"
    fi
elif [[ -n "$LOCAL_FILE" ]]; then
    if [[ ! -f "$LOCAL_FILE" ]]; then
        msg "错误: 找不到本地归档文件 $LOCAL_FILE" "Error: local archive not found: $LOCAL_FILE" >&2
        exit 1
    fi
    msg "==> 解压本地压缩包: $LOCAL_FILE" "==> Extracting local archive: $LOCAL_FILE"
    tar -xzf "$LOCAL_FILE" -C "$TMP_DIR"
    SRC_ROOT="$(find "$TMP_DIR" -maxdepth 2 -type d -name "AppLook-Linux-*" | head -n 1)"
    if [[ -z "$SRC_ROOT" ]]; then
        SRC_ROOT="$TMP_DIR"
    fi
else
    UNAME_ARCH="$(uname -m)"
    case "$UNAME_ARCH" in
        x86_64|amd64) ARCH_TAG="x86_64" ;;
        aarch64|arm64) ARCH_TAG="arm64" ;;
        *)
            msg "错误: 暂未提供预编译架构 $UNAME_ARCH，请使用 --from-source 从源码构建" \
                "Error: no prebuilt binary for $UNAME_ARCH; please use --from-source" >&2
            exit 1
            ;;
    esac
    TAR_NAME="AppLook-Linux-${ARCH_TAG}.tar.gz"
    if [[ "$VERSION" == "latest" ]]; then
        BASE_URL="https://github.com/${REPO}/releases/latest/download"
    else
        BASE_URL="https://github.com/${REPO}/releases/download/${VERSION}"
    fi
    TAR_PATH="$TMP_DIR/$TAR_NAME"
    msg "==> 正在从 GitHub Releases 下载 ${TAR_NAME} (${VERSION})..." \
        "==> Downloading ${TAR_NAME} (${VERSION}) from GitHub Releases..."
    if ! curl -fL --progress-bar "${BASE_URL}/${TAR_NAME}" -o "$TAR_PATH"; then
        msg "下载失败，请检查网络连接或使用 --from-source 从源码构建" \
            "Download failed; check your network or build locally with --from-source" >&2
        exit 1
    fi

    # 尝试拉取 SHA256SUMS.txt 校验归档完整性
    if command -v sha256sum >/dev/null 2>&1; then
        SUMS_PATH="$TMP_DIR/SHA256SUMS.txt"
        if curl -fsSL "${BASE_URL}/SHA256SUMS.txt" -o "$SUMS_PATH" 2>/dev/null; then
            EXPECTED_LINE="$(grep -E "[[:space:]]${TAR_NAME}\$" "$SUMS_PATH" | head -n 1 || true)"
            if [[ -n "$EXPECTED_LINE" ]]; then
                msg "==> 校验 SHA-256 完整性..." "==> Verifying SHA-256 checksum..."
                (cd "$TMP_DIR" && printf '%s\n' "$EXPECTED_LINE" | sha256sum -c - >/dev/null)
            fi
        fi
    fi

    tar -xzf "$TAR_PATH" -C "$TMP_DIR"
    SRC_ROOT="$(find "$TMP_DIR" -maxdepth 2 -type d -name "AppLook-Linux-*" | head -n 1)"
    if [[ -z "$SRC_ROOT" ]]; then
        SRC_ROOT="$TMP_DIR"
    fi
fi

if [[ ! -f "$SRC_ROOT/bin/applook-linux" ]]; then
    msg "错误: 安装包中缺少 bin/applook-linux" "Error: bin/applook-linux not found in archive" >&2
    exit 1
fi

msg "==> 安装可执行文件至 $BIN_DIR..." "==> Installing binaries to $BIN_DIR..."
mkdir -p "$BIN_DIR" "$MIME_DIR" "$THUMB_DIR" "$APP_DIR" "$ICON_DIR" "$KDE_MENU_DIR"
install -m 0755 "$SRC_ROOT/bin/applook-linux" "$BIN_DIR/applook-linux"
if [[ -f "$SRC_ROOT/bin/applook-cli" ]]; then
    install -m 0755 "$SRC_ROOT/bin/applook-cli" "$BIN_DIR/applook-cli"
fi
ln -sf "$BIN_DIR/applook-linux" "$BIN_DIR/applook-thumbnailer"

# 安全转义路径以用于 sed 替换模板占位符
ESCAPED_BIN_DIR="$(printf '%s\n' "$BIN_DIR" | sed -e 's/[&|\/]/\\&/g')"

msg "==> 注册 freedesktop MIME 类型、缩略图器与桌面快捷入口..." \
    "==> Registering freedesktop MIME types, thumbnailer, and desktop entries..."
install -m 0644 "$SRC_ROOT/linux/applook-mime.xml" "$MIME_DIR/applook-mime.xml"
sed "s|@BIN_DIR@|${ESCAPED_BIN_DIR}|g" "$SRC_ROOT/linux/applook.thumbnailer" > "$THUMB_DIR/applook.thumbnailer"
sed "s|@BIN_DIR@|${ESCAPED_BIN_DIR}|g" "$SRC_ROOT/linux/applook.desktop" > "$APP_DIR/applook.desktop"
sed "s|@BIN_DIR@|${ESCAPED_BIN_DIR}|g" "$SRC_ROOT/linux/applook-dolphin.desktop" > "$KDE_MENU_DIR/applook-dolphin.desktop"
chmod 0644 "$THUMB_DIR/applook.thumbnailer" "$APP_DIR/applook.desktop" "$KDE_MENU_DIR/applook-dolphin.desktop"

if [[ -f "$SRC_ROOT/assets/applook-icon.png" ]]; then
    install -m 0644 "$SRC_ROOT/assets/applook-icon.png" "$ICON_DIR/applook.png"
fi

refresh_desktop_caches

msg "✓ AppLook Linux 安装完成！" "✓ AppLook Linux installed successfully!"
msg "  - 缩略图器: $THUMB_DIR/applook.thumbnailer（支持 Nautilus / Dolphin / Thunar / Nemo / RustyFiles）" \
    "  - Thumbnailer: $THUMB_DIR/applook.thumbnailer (Nautilus / Dolphin / Thunar / Nemo / RustyFiles)"
msg "  - 预览命令: $BIN_DIR/applook-linux <安装包或游戏包>" \
    "  - Preview CLI: $BIN_DIR/applook-linux <package_or_game>"

case ":${PATH:-}:" in
    *":${BIN_DIR}:"*) ;;
    *)
        msg "提示: $BIN_DIR 当前不在 PATH 中，建议将其加入 ~/.bashrc 或 ~/.zshrc" \
            "Note: $BIN_DIR is not in PATH; consider adding it to ~/.bashrc or ~/.zshrc"
        ;;
esac
