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
    <td align="center" width="25%"><h3>16+</h3>支持包格式<br><sub>APK、AAB、IPA、HAP、MSIX…</sub></td>
    <td align="center" width="25%"><h3>零外依</h3>纯 Rust 解析<br><sub>无需 aapt / bundletool / OpenSSL</sub></td>
    <td align="center" width="25%"><h3>macOS 15+</h3>现代 <code>.appex</code><br><sub>数据型预览与图标缩略图扩展</sub></td>
    <td align="center" width="25%"><h3>RustyFiles</h3>开箱即用<br><sub>原生兼容 macOS 与 Windows 版</sub></td>
  </tr>
</table>

---

## 支持格式

| 生态 | 支持扩展名 | 提取与展示内容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | 应用名、包名、版本号/Build、minSdk / targetSdk / compileSdk、ABI 与纯 64 位判定、**参考 LibChecker 的原生库 `.so` 详细体检与 Android 15+ 16KB 页对齐检测**、内置框架/SDK/商业加固壳规则识别（Flutter、React Native、Unity、Kotlin、Compose、MMKV、360/乐固/聚安全/梆梆等）、四大组件明细与 `exported` 标记、MultiDex 数量、AGP 版本、权限与特性、签名方案（`v1`/`v2`/`v3`/`v3.1`）与 X.509 证书指纹、AAB Protobuf 清单/动态模块、高密度及 Adaptive 图标 |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | 应用名、Bundle ID、版本号/Build、最低系统、SDK、设备家族、**参考 BinaryExplorer / IPAAuditor 的 Mach-O 安全体检（架构切片、FairPlay 加密/已砸壳识别、PIE、Swift/ObjC、动态链接库）**、内嵌 `Frameworks`/`PlugIns`/`Watch` 扫描、**iOS 17+ `PrivacyInfo.xcprivacy` 隐私清单体检**、URL Schemes 与后台模式、**自动解码 iOS CgBI PNG 图标**、`embedded.mobileprovision`（Profile 类型、Team、UUID、过期状态、设备列表、开发者证书）、Entitlements、ATS、`iTunesMetadata.plist`、Archive 备注 |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) 与 FA (`config.json`) 包名、版本、API 等级、模块类型、设备类型、权限清单、原生 ABI 与图标 |
| **Windows / 包** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 应用/包名、发布者、版本、架构、最低/测试系统版本、Capabilities、Logo 图标与描述 |

---

## 仓库架构

```text
applook/
├── crates/
│   ├── applook-core/          # 纯 Rust 解析核心（AXML / ARSC / AAB Protobuf / Plist / CgBI PNG / X.509）+ HTML 渲染 + C FFI
│   └── applook-cli/           # 命令行调试工具（输出摘要、JSON、导出 HTML 预览与 PNG 图标）
├── macos/                     # macOS 宿主 App + 现代 .appex 扩展（QLPreview + QLThumbnail）
│   ├── project.yml            # XcodeGen 声明式工程配置
│   └── scripts/build.sh       # 一键构建 AppLook.app
├── windows/                   # Windows QL-Win/QuickLook 原生 WPF 插件（.qlplugin）
│   ├── QuickLook.Plugin.AppLook/
│   └── scripts/build-qlplugin.ps1
└── .github/workflows/build.yml # 双平台 CI 自动构建（macOS 通用包 + Windows x64/ARM64）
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

### Windows（适配 RustyFiles Windows 版与资源管理器）

RustyFiles Windows 版原生支持通过管道对接 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。

#### 方式一：PowerShell 一键安装（推荐）

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

> 自动检测并引导通过 `winget` 安装 `QL-Win/QuickLook`、自动下载最新版 `QuickLook.Plugin.AppLook.qlplugin` 装入插件目录并重启 QuickLook。

#### 方式二：双击 `.qlplugin` 或从源码构建

1. 从 [GitHub Releases](https://github.com/lx8s8/applook/releases) 下载 `QuickLook.Plugin.AppLook.qlplugin`，或从源码编译：
   ```powershell
   .\windows\scripts\build-qlplugin.ps1 -Arch x64
   ```
2. 确保已安装并运行 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。
3. 选中 `QuickLook.Plugin.AppLook.qlplugin`，按 <kbd>空格</kbd> 点击 **Install** 并重启 QuickLook。
4. 在 **RustyFiles** 中打开 **设置 › DirectLook › Space opens QuickLook** 即可生效。

---

## 命令行调试与测试

```bash
# 查看应用包摘要
cargo run -p applook-cli -- /path/to/app.apk

# 导出 JSON、HTML 预览页与归一化后的 PNG 图标
cargo run -p applook-cli -- /path/to/app.aab --json --html /tmp/preview.html --icon /tmp/icon.png

# 运行全格式集成测试（二进制 APK、Protobuf AAB、APKM、CgBI IPA、HAP、MSIX、NUPKG、C FFI）
cargo test --workspace
```

## 致谢

参考与受启发于 [QLAppBundle](https://github.com/relikd/QLAppBundle)、[RustyFiles](https://github.com/gelenmedya/rustyfiles) 与 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。

## 开源协议

[MIT](LICENSE)
