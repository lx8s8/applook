<p align="center">
  <a href="README.md">English</a> ·
  <b>简体中文</b> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <a href="README.fr.md">Français</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>移动应用、桌面安装包与主机游戏包 <kbd>空格</kbd> 快速预览与图标缩略图工具。</b><br>
  一份纯 Rust 核心解析引擎，同时驱动 <b>macOS</b>、<b>Windows</b> 与 <b>Linux</b> 原生预览与缩略图扩展。<br>
  无缝适配 <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS 访达（Finder）、Windows 资源管理器与 Linux 桌面文件管理器（Nautilus / Dolphin / Thunar / Nemo）。
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Linux x86_64 & ARM64" src="https://img.shields.io/badge/Linux-x86__64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>30+</h3>支持应用与游戏格式<br><sub>APK、IPA、HAP、PKG、NSP、XCI、ISO…</sub></td>
    <td align="center" width="25%"><h3>零外依</h3>纯 Rust 核心<br><sub>离线 LibChecker 规则 · 14 国语言</sub></td>
    <td align="center" width="25%"><h3>三端全覆盖</h3>macOS / Win / Linux<br><sub>游戏卡片 · 批量改名 · 双包对比</sub></td>
    <td align="center" width="25%"><h3>RustyFiles</h3>开箱即用<br><sub>Finder · 资源管理器 · Nautilus · Dolphin</sub></td>
  </tr>
</table>

---

## 支持格式

| 生态 | 支持扩展名 | 提取与展示内容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | 应用名、包名、版本号/Build、minSdk / targetSdk / compileSdk、**包体积构成可视化条**、ABI 与纯 64 位判定、**参考 LibChecker 的架构 Tab 切换 `.so` 体检与 Android 15+ 16KB 页对齐检测**、**离线内置 3,000+ LibChecker-Rules 规则（支持点击弹出中英库详情）**、四大组件明细与 `exported` 标记、**敏感权限风险分级与离线实时搜索**、MultiDex、AGP 版本、**APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509 证书与 SHA-256 / SHA-1 / MD5 一键复制**、**Adaptive Icon 前景/背景合成与纯 `<vector>` 矢量光栅化**、AAR (`classes.jar` / `proguard.txt` / `R.txt` / `prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | 应用名、Bundle ID、版本号/Build、最低系统、SDK、**包体积构成条**、**Mach-O 安全体检（架构切片、FairPlay 加密/砸壳识别、PIE、Swift/ObjC、动态链接库）**、内嵌 `Frameworks`/`PlugIns`/`Watch`、**iOS 17+ `PrivacyInfo.xcprivacy` 隐私清单体检**、风险分级 `NS*UsageDescription` 权限、**自动解码 CgBI PNG 与 `Assets.car` (BOM/LZFSE) 高清图标提取**、`embedded.mobileprovision` 与证书、Entitlements、ATS、`iTunesMetadata.plist`、**macOS 扁平 XAR `.pkg`（`Distribution` / `PackageInfo` / 安装脚本安全审计与签名证书）** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage (`module.json`) 与 FA (`config.json`) 包名、**通过二进制 `resources.index` (RestoolV2) 解析真实应用名**、`.app` 整包与 `.hsp` 动态共享包分析、API 等级、设备类型、风险分级权限、原生 ELF `.so` 与图标 |
| **Linux / 越狱插件** | `.deb` | 纯 Rust `ar` + `tar` (`gz`/`xz`/`zst`) 解析：`control` 元数据、依赖与维护者脚本警告、**iOS 越狱 Tweak 自动识别（MobileSubstrate 与 Rootless `/var/jb`、`.dylib` Mach-O 架构与 `.plist` 注入目标）** |
| **Windows / 包** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 应用/包名、发布者、版本、架构、最低/测试系统版本、Capabilities、包体积构成、Logo 图标与描述 |
| **主机游戏包** | `.pkg` (PS3/PS4/PS5)、`.exfat`、`.ffpfsc`、`.nsp`、`.xci`、`.xex`、STFS (`CON`/`LIVE`/`PIRS`)、主机 `.iso` (PS2/PS3/Xbox 360)、解包目录 (PS5 App / PS3 / Wii U NUS / Xbox 360 GOD) | **文件头魔数精确区分 `.pkg`**（`xar!` macOS 安装包 vs `\x7fFIH`/`\x7fLIH`/`\x7fCNT`/`\x7fPKG` PlayStation 游戏包）、**双栏氛围封面 + 5 标签工作台（概览 / 文件 / 图集 / 奖杯 / 原始参数）**、PS4/PS5 `trophy00.ucp` 与 `trophy00.trp`（AES-128 ESFM 解密与奖杯图标还原）、PS5 `.ffpfsc` 按需块解压、Switch `.nsp`/`.xci`（支持 `*.cnmt.xml` 与自备 `prod.keys` 解密二进制 `*.cnmt.nca` 及 Control NCA）、离线 1200×630 分享卡片 PNG 导出、规范重命名与回滚日志 |

## v0.4.0 新特性亮点

- **主机游戏全格式深度预览**：纯 Rust 离线支持 PS5/PS4/PS3/PS2、Nintendo Switch、Wii U NUS 与 Xbox 360 安装包/光盘镜像/解包目录；提供氛围封面双栏布局、奖杯解密列表、内嵌图集画廊与离线 1200×630 分享卡片 PNG 导出，且自动按文件头魔数区分 macOS 与 PlayStation `.pkg`（普通非游戏 `.iso` 自动回退系统默认处理）。
- **Linux 全栈支持（零 GTK/WebKit 依赖）**：纯 Rust 单二进制 `applook-linux`，同时提供 freedesktop 缩略图生成器（Nautilus / Dolphin / Thunar / Nemo / RustyFiles）与零白闪本地回环预览工作台（支持同目录 `←`/`→` 切换、双包 Diff、规范重命名/撤销与导出），并提供 `x86_64` 与 `arm64` 免 root 一键安装脚本。
- **规范批量重命名与一键撤销**：macOS 宿主 App 新增 **「批量重命名文件夹」** 图形工作台，Linux 工作台与 CLI 同步支持 `--batch-rename` / `--revert`，自动写入 JSONL 回滚日志随时还原。
- **内置版本检查与自动下载更新（macOS &amp; Windows）**：自动按频控检测 GitHub Releases 新版，展示更新日志、自动对接 `SHA256SUMS.txt` 校验并一键下载安装重启。
- **跨端视觉与流畅度打磨**：macOS 双 WebView 离屏无缝切换彻底消除白闪与底部留白；Windows 彻底修复高 DPI 下 Android 架构（如 `x86`）与 SDK 标签圆角被截成倒角的问题。
- **双端独立桌面 App、Diff 与 14 国语言**：macOS 与 Windows (`AppLook.exe`) 独立桌面端均支持双包 Diff 对比、一键 `ADB 安装`、导出 PNG/Markdown/JSON 与 14 国语言。完整版本历史见 [CHANGELOG.md](CHANGELOG.md)。

---

## 仓库架构

```text
applook/
├── crates/
│   ├── applook-core/          # 纯 Rust 核心引擎（AXML / ARSC / Protobuf / Vector SVG / Assets.car / XAR / DEB / APK SigBlock / RestoolV2 / 主机游戏）+ Diff + 跨平台缩略图渲染 + HTML/MD 渲染 + C FFI
│   ├── applook-cli/           # 命令行工具（摘要、JSON、HTML、Markdown 报告、PNG 图标、--diff 双包对比、--batch-rename）
│   ├── applook-linux/         # 纯 Rust Linux freedesktop 缩略图生成器 + 零依赖本地回环交互预览工作台
│   └── applook-win-thumb/     # 纯 Rust Windows Shell IThumbnailProvider COM 缩略图扩展（圆角真图标 + 格式角标）
├── linux/                     # freedesktop 共享 MIME 定义、.thumbnailer 缩略图器、.desktop 入口与 KDE Dolphin 右键菜单
├── macos/                     # macOS 宿主 App（Diff、导出、ADB 安装、批量重命名）+ 现代 .appex 扩展（QLPreview + QLThumbnail）
├── windows/                   # Windows 独立桌面程序（AppLook.exe：Diff、导出、ADB 安装、集成诊断）+ QL-Win/QuickLook 插件（.qlplugin）
└── .github/workflows/         # 三端 CI 自动构建发布（macOS / Windows / Linux）+ 每周自动同步 LibChecker-Rules PR
```

---

## 编译与安装

### macOS（适配 RustyFiles macOS 版与访达）

RustyFiles macOS 版按 <kbd>空格</kbd> 直接调用系统原生 `QLPreviewPanel`，安装 `AppLook.app` 后在 **RustyFiles** 与 **Finder** 中均可即刻预览（应用内已内置 **14 国语言**并自动跟随系统语言），并在文件列表显示带格式角标的真实应用图标。

#### 方式一：终端一键安装（推荐）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

> 自动从 GitHub Releases 下载最新通用版、安装到 `/Applications/AppLook.app`、自动清除 `com.apple.quarantine` 隔离属性、注册并启用 `QLPreview` 与 `QLThumbnail` 双扩展并刷新缩略图缓存。  
> 如已手动下载本地 `.dmg` / `.zip`，也可离线一键安装：`bash scripts/install-macos.sh --file ~/Downloads/AppLook-macOS-universal.dmg`

#### 方式二：DMG 镜像可视化安装

前往 [GitHub Releases](https://github.com/lx8s8/applook/releases) 下载 **`AppLook-macOS-universal.dmg`**，打开后直接双击 **`Install & Enable Quick Look.command`** 即可自动安装、去隔离并启用双扩展（或手动将 `AppLook.app` 拖入 `Applications`）。

#### 方式三：从源码构建

**环境要求**：Rust (`cargo`)、Xcode、`xcodegen`（`brew install xcodegen`）。

```bash
# 一键编译、安装至 /Applications/AppLook.app 并自动注册启用 Quick Look 双扩展
./macos/scripts/build.sh --install

# 或编译 Apple Silicon + Intel 通用包并生成 DMG 镜像
UNIVERSAL=1 ./macos/scripts/build.sh && ./macos/scripts/create-dmg.sh
```

- 打开 **AppLook.app** 点击 **「文件关联设置…」** 可按需勾选需要双击默认由 AppLook 打开的包格式（自动备份原默认程序，随时取消还原）。
- 可在 **系统设置 › 通用 › 登录项与扩展 › 快速查看（Quick Look）** 中确认 **`AppLook Preview`** 与 **`AppLook Thumbnail`** 已启用。
- 若旧缓存未刷新，可执行：
  ```bash
  qlmanage -r && qlmanage -r cache
  ```

> **自定义样式**：在 `~/Library/Containers/com.applook.AppLook.QLPreview/Data/Documents/custom.css` 放置 CSS 文件即可自定义预览主题。

---

### Windows（独立桌面程序 + 适配 RustyFiles Windows 版与资源管理器）

Windows 版同时提供 **独立桌面程序 `AppLook.exe`**（开始菜单直接启动，支持拖放分析、双包 Diff 对比、导出 PNG/Markdown/JSON、一键 ADB 安装、文件关联设置及 Windows 集成诊断）与 **QuickLook 空格预览插件**（完美对接 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) 与 RustyFiles）。

#### 方式一：PowerShell 一键安装（推荐，普通终端即可，无需管理员权限）

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

> 自动检测并引导通过 `winget` 安装 `QL-Win/QuickLook`、自动安装 **AppLook 独立桌面程序（写入开始菜单）**、最新版 `QuickLook.Plugin.AppLook.qlplugin` 以及免管理员 **Windows 资源管理器 / RustyFiles 缩略图扩展**（已内置 `ExecutionPolicy Bypass`，默认策略下也能直接注册；即使在管理员终端运行也会自动降权启动 QuickLook，避免 RustyFiles 管道被拦截）。
> 可按需附加参数：`-SkipDesktopApp`、`-SkipThumbnails`、`-EnableRustyFilesQuickLook`。

#### 方式二：手动安装或从源码构建

1. 从 [GitHub Releases](https://github.com/lx8s8/applook/releases) 下载 `AppLook-Windows-App.zip` 与 `QuickLook.Plugin.AppLook.qlplugin`，或从源码一键编译打包：
   ```powershell
   .\windows\scripts\build-qlplugin.ps1 -Arch x64
   ```
2. 确保已以 **普通用户权限** 运行 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。
3. 选中 `QuickLook.Plugin.AppLook.qlplugin`，按 <kbd>空格</kbd> 点击 **Install** 并重启 QuickLook。
4. 在 **RustyFiles** 中打开 **设置 › DirectLook › Space opens QuickLook**（或在 `AppLook` 独立程序的 **「Windows 集成与诊断…」** 中一键检测与开启）即可生效。

---

### Linux（适配 GNOME / KDE / XFCE / Cinnamon 与 RustyFiles）

Linux 版采用零 GTK/WebKit 系统依赖的纯 Rust 单二进制设计（`applook-linux`），同时兼具标准 **freedesktop 缩略图生成器**（`applook-thumbnailer`）与轻量**本地回环桌面预览工作台**（支持同目录 `←`/`→` 零闪烁切换、双包 Diff、规范重命名与一键撤销、PNG/Markdown/JSON 导出及 GitHub 新版检测）。

#### 方式一：免 root 一键安装（推荐，`x86_64` 与 `arm64`）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

> 自动免 `sudo` 安装至 `~/.local/bin` 与 `~/.local/share`：自动注册共享 MIME 类型（包含 PlayStation `.pkg`、`.ffpfsc`、Switch `.nsp`/`.xci` 与 Xbox 360 无扩展名 STFS 文件头魔数识别）、freedesktop 缩略图器、文件管理器「打开方式」与 KDE Dolphin 右键菜单；普通非游戏 `.iso` 会自动跳过并回退系统默认图标。

#### 方式二：从源码编译安装或卸载

```bash
# 直接在仓库目录通过 cargo 编译并用户级安装
bash scripts/install-linux.sh --from-source

# 预览单个应用包或主机游戏包（方向键可无缝切换同目录其余包）
applook-linux /path/to/game.pkg

# 双包版本 Diff 对比
applook-linux --diff /path/to/old.apk /path/to/new.apk

# 完整卸载
bash scripts/install-linux.sh --uninstall
```

> **自定义样式**：在 `~/.config/applook/custom.css` 放置 CSS 文件即可自定义 Linux 预览工作台的外观。

---

## 命令行调试与测试

```bash
# 查看应用包摘要
cargo run -p applook-cli -- /path/to/app.apk

# 导出 JSON、HTML 预览页、Markdown 审计报告与归一化 PNG 图标
cargo run -p applook-cli -- /path/to/app.aab --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png

# 双包版本 Diff 对比
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html

# 批量规范重命名文件夹（默认仅预览，加 --apply 执行，加 --revert <日志> 一键还原）
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"

# 运行全格式集成测试
cargo test --workspace
```

## 致谢

参考与受启发于 [QLAppBundle](https://github.com/relikd/QLAppBundle)、[pkg-viewer](https://github.com/Loopayeh/pkg-viewer)、[RustyFiles](https://github.com/gelenmedya/rustyfiles) 与 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。

## 开源协议

[MIT](LICENSE)
