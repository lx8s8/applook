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
  <b>移动与桌面应用安装包 <kbd>空格</kbd> 快速预览与图标缩略图插件。</b><br>
  一份纯 Rust 核心解析引擎，同时驱动 <b>macOS</b> 与 <b>Windows</b> 原生快速预览扩展。<br>
  无缝适配 <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS 访达（Finder）与 Windows 资源管理器。
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>21+</h3>支持包格式<br><sub>APK、AAB、IPA、HAP、AAR、DEB、PKG…</sub></td>
    <td align="center" width="25%"><h3>零外依</h3>纯 Rust 核心<br><sub>离线 LibChecker 规则 · 14 国语言</sub></td>
    <td align="center" width="25%"><h3>双端全能</h3>预览 + 缩略图<br><sub>角标图标 · 双包对比 · ADB 安装</sub></td>
    <td align="center" width="25%"><h3>RustyFiles</h3>开箱即用<br><sub>原生兼容 macOS 与 Windows 版</sub></td>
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

## v0.3.0 新特性亮点

- **双包版本对比 (Diff Mode)**：把两个包同时拖进 AppLook 窗口（或点击 **「对比…」** / 使用 `applook-cli --diff old new`），一目了然对比体积增减、版本与 SDK 变更、签名证书一致性告警、权限/SDK/原生库/`exported` 组件增删。
- **高效开发者工具栏**：签名证书 `SHA-256` / `SHA-1` / `MD5` 与文件 `SHA-256` 一键复制；支持一键导出高清 `.png` 图标、Markdown 审计报告 (`.md`) 与 `.json`；macOS 与 Windows 独立桌面窗口均支持自动检测本机 `adb` 并提供 **一键 `ADB 安装`**。
- **Windows 资源管理器 / RustyFiles 缩略图图标**：纯 Rust 编写的免管理员 HKCU COM 扩展（`applook_thumb.dll`），在 Windows 文件夹内直接渲染带格式角标的透明圆角真图标。
- **全端 14 国语言国际化**：预览报告、macOS 宿主应用与 Windows WPF 插件自动跟随系统语言。

---

## 仓库架构

```text
applook/
├── crates/
│   ├── applook-core/          # 纯 Rust 核心引擎（AXML / ARSC / Protobuf / Vector SVG / Assets.car / XAR / DEB / APK SigBlock / RestoolV2）+ Diff + HTML/MD 渲染 + C FFI
│   ├── applook-cli/           # 命令行工具（摘要、JSON、HTML、Markdown 报告、PNG 图标、--diff 双包对比）
│   └── applook-win-thumb/     # 纯 Rust Windows Shell IThumbnailProvider COM 缩略图扩展（圆角真图标 + 格式角标）
├── macos/                     # macOS 宿主 App（Diff、导出、ADB 安装）+ 现代 .appex 扩展（QLPreview + QLThumbnail）
├── windows/                   # Windows 独立桌面程序（AppLook.exe：Diff、导出、ADB 安装、集成诊断）+ QL-Win/QuickLook 插件（.qlplugin）
└── .github/workflows/         # 双平台 CI 自动构建发布 + 每周自动同步 LibChecker-Rules PR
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

## 命令行调试与测试

```bash
# 查看应用包摘要
cargo run -p applook-cli -- /path/to/app.apk

# 导出 JSON、HTML 预览页、Markdown 审计报告与归一化 PNG 图标
cargo run -p applook-cli -- /path/to/app.aab --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png

# 双包版本 Diff 对比
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html

# 运行全格式集成测试
cargo test --workspace
```

## 致谢

参考与受启发于 [QLAppBundle](https://github.com/relikd/QLAppBundle)、[RustyFiles](https://github.com/gelenmedya/rustyfiles) 与 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。

## 开源协议

[MIT](LICENSE)
