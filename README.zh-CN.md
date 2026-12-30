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
    <td align="center" width="25%"><h3>30+</h3>支持格式<br><sub>APK、IPA、HAP、PKG、NSP、XCI、ISO…</sub></td>
    <td align="center" width="25%"><h3>纯离线</h3>零额外依赖<br><sub>内置 SDK 规则库 · 14 国语言</sub></td>
    <td align="center" width="25%"><h3>全平台</h3>macOS / Win / Linux<br><sub>游戏卡片 · 批量改名 · 双包对比</sub></td>
    <td align="center" width="25%"><h3>开箱即用</h3>无缝系统集成<br><sub>RustyFiles · Finder · 资源管理器 · Nautilus</sub></td>
  </tr>
</table>

---

## 支持格式

| 生态 | 支持扩展名 | 解析与展示内容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | 应用名、包名、版本与 SDK 信息、**体积构成条**、ABI 与 64 位检测、**原生库 (`.so`) 分类查看与 Android 15+ 16KB 对齐检测**、**内置 3,000+ 离线 SDK/框架识别规则（点击看详情）**、四大组件与 `exported` 标记、**权限风险分级与搜索**、MultiDex、AGP 版本、**签名证书 (`v1`–`v3.1`) 与哈希一键复制**、**自适应图标与矢量图标渲染**、AAR 结构分析 |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | 应用名、Bundle ID、版本与系统要求、**体积构成条**、**可执行文件分析（架构、加密状态、PIE、Swift/ObjC、动态库）**、内嵌扩展与 Watch 应用、**iOS 隐私清单 (`PrivacyInfo`)**、隐私权限分级、**高清图标提取（支持 CgBI 与 `Assets.car`）**、描述文件与证书、Entitlements、ATS、**macOS `.pkg` 组件、安装脚本提示与签名证书** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage / FA 应用信息、**自动解析真实应用名**、`.app` 整包与 `.hsp` 共享包、API 等级、设备类型、权限分级、原生库与图标 |
| **Linux / 越狱插件** | `.deb` | 包信息、依赖关系与安装脚本提示；**自动识别 iOS 越狱插件（注入目标与动态库信息）** |
| **Windows / 包** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 应用/包名、发布者、版本、架构、系统要求、权限能力、体积构成与图标 |
| **主机游戏包** | `.pkg` (PS3/PS4/PS5)、`.exfat`、`.ffpfsc`、`.nsp`、`.xci`、`.xex`、STFS (`CON`/`LIVE`/`PIRS`)、主机 `.iso` (PS2/PS3/Xbox 360)、解包目录 (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **自动区分 macOS 与 PlayStation `.pkg`（不影响普通系统 `.iso`）**、**双栏封面视图（概览 / 文件 / 图集 / 奖杯 / 参数）**、PS4/PS5 奖杯列表与图标解析、支持 PS5 压缩镜像 (`.ffpfsc`)、Switch `.nsp`/`.xci`（可导入自备 `prod.keys` 解析封面与标题）、导出分享卡片图、批量重命名与撤销 |

## v0.4.0 新特性亮点

- **主机游戏全格式预览**：离线支持 PS5/PS4/PS3/PS2、Nintendo Switch、Wii U 与 Xbox 360 安装包、光盘镜像和游戏目录；提供双栏封面视图、奖杯与图集查看、导出分享卡片图，并自动区分 macOS 与 PlayStation `.pkg`（普通非游戏 `.iso` 保持系统默认打开方式）。
- **Linux 完整支持**：单一独立可执行文件 `applook-linux`（无需安装额外桌面库），同时提供文件管理器缩略图（Nautilus / Dolphin / Thunar / Nemo / RustyFiles）与轻量预览窗口（支持 `←`/`→` 切换同目录文件、对比、重命名/撤销与导出），提供 `x86_64` 与 `arm64` 免 root 一键安装脚本。
- **批量重命名与撤销**：macOS 应用内置「批量重命名」窗口，Linux 预览窗与 CLI 同步支持 `--batch-rename` / `--revert`，自动保存日志，随时一键还原。
- **自动检查更新（macOS &amp; Windows）**：定期检查 GitHub Releases 新版本，支持查看更新日志、校验文件完整性并一键更新重启。
- **视觉与流畅度优化**：消除 macOS 切换预览时的闪白与底部留白；修复 Windows 高分屏下标签圆角显示异常。
- **独立桌面端、双包对比与 14 国语言**：macOS 与 Windows (`AppLook.exe`) 独立桌面端均支持双包对比、一键 `ADB 安装`、导出 PNG/Markdown/JSON 与 14 国语言。完整记录见 [CHANGELOG.md](CHANGELOG.md)。

---

## 仓库架构

```text
applook/
├── crates/
│   ├── applook-core/          # 纯 Rust 核心解析引擎（移动包 / 桌面包 / 主机游戏包）+ 对比 + 缩略图渲染 + HTML/MD 导出 + C FFI
│   ├── applook-cli/           # 命令行工具（摘要、JSON、HTML、Markdown 报告、图标导出、--diff、--batch-rename）
│   ├── applook-linux/         # Linux 缩略图生成器 + 轻量预览窗口
│   └── applook-win-thumb/     # Windows 文件管理器缩略图扩展（圆角图标 + 格式角标）
├── linux/                     # Linux 文件类型定义、缩略图配置、桌面入口与 KDE Dolphin 右键菜单
├── macos/                     # macOS 桌面应用 + Quick Look 预览与缩略图扩展
├── windows/                   # Windows 桌面应用（AppLook.exe）+ QL-Win/QuickLook 插件（.qlplugin）
└── .github/workflows/         # 三端自动构建发布（macOS / Windows / Linux）+ 规则库定期同步
```

---

## 编译与安装

### macOS（适配 RustyFiles macOS 版与访达）

RustyFiles macOS 版按 <kbd>空格</kbd> 直接调用系统原生 `QLPreviewPanel`，安装 `AppLook.app` 后在 **RustyFiles** 与 **Finder** 中均可即刻预览（应用内已内置 **14 国语言**并自动跟随系统语言），并在文件列表显示带格式角标的真实应用图标。

#### 方式一：终端一键安装（推荐）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

> 自动下载最新通用版安装至 `/Applications/AppLook.app`，解除系统安全隔离、启用 Quick Look 预览与缩略图扩展并刷新缓存。  
> 也可对已下载的本地 `.dmg` / `.zip` 离线安装：`bash scripts/install-macos.sh --file ~/Downloads/AppLook-macOS-universal.dmg`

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

> 自动检测并安装 `QL-Win/QuickLook`、**AppLook 桌面端（写入开始菜单）**、QuickLook 插件及文件缩略图扩展（无需管理员权限；避免因提权导致与 RustyFiles 通信异常）。
> 可按需附加参数：`-SkipDesktopApp`、`-SkipThumbnails`、`-EnableRustyFilesQuickLook`。

#### 方式二：手动安装或从源码构建

1. 从 [GitHub Releases](https://github.com/lx8s8/applook/releases) 下载 `AppLook-Windows-App.zip` 与 `QuickLook.Plugin.AppLook.qlplugin`，或从源码一键编译打包：
   ```powershell
   .\windows\scripts\build-qlplugin.ps1 -Arch x64
   ```
2. 确保已以 **普通用户权限** 运行 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。
3. 选中 `QuickLook.Plugin.AppLook.qlplugin`，按 <kbd>空格</kbd> 点击 **Install** 并重启 QuickLook。
4. 在 **RustyFiles** 中打开 **设置 › DirectLook › Space opens QuickLook**（或在 `AppLook` 桌面端的 **「集成设置…」** 中一键检测与开启）即可生效。

---

### Linux（适配 GNOME / KDE / XFCE / Cinnamon 与 RustyFiles）

Linux 版采用单文件独立运行设计（`applook-linux`，无需安装额外桌面库），同时提供**文件管理器缩略图**与**轻量预览窗口**（支持 `←`/`→` 切换同目录文件、双包对比、重命名与撤销、导出及检查更新）。

#### 方式一：免 root 一键安装（推荐，`x86_64` 与 `arm64`）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

> 无需 `sudo`，自动安装至 `~/.local/bin` 与 `~/.local/share`：注册文件类型识别（支持 PlayStation / Switch / Xbox 360 等格式，自动跳过普通 `.iso`）、文件管理器缩略图、「打开方式」及 KDE Dolphin 右键菜单。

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
