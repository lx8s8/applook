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
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | 应用名、包名、版本号/Build、minSdk / targetSdk / compileSdk、ABI 架构、权限清单、必需/可选特性、Launcher Activity 与四大组件统计、`debuggable` 调试包警示、签名方案（`v1`/`v2`/`v3`/`v3.1`）与 X.509 证书摘要（SHA-256）、AAB Protobuf 清单/资源与动态模块、分包文件列表、高密度及 Adaptive Icon 图标 |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | 应用名、Bundle ID、版本号/Build、最低系统、编译 SDK、设备家族、扩展点类型、**自动解码 iOS CgBI 魔改 PNG 图标**、`embedded.mobileprovision`（Profile 类型、Team、UUID、过期状态高亮、设备列表、开发者证书 X.509）、Entitlements、ATS (`NSAppTransportSecurity`)、`iTunesMetadata.plist`、Archive 备注、支持语言 |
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

RustyFiles macOS 版按 <kbd>空格</kbd> 直接调用系统原生 `QLPreviewPanel`，安装 `AppLook.app` 后在 **RustyFiles** 与 **Finder** 中均可即刻预览并在文件列表显示真实应用图标。

**环境要求**：Rust (`cargo`)、Xcode、`xcodegen`（`brew install xcodegen`）。

```bash
# 1. 编译本机架构（加 UNIVERSAL=1 可编译 Apple Silicon + Intel 通用包）
./macos/scripts/build.sh

# 2. 安装到应用程序并启动一次以注册 Quick Look 扩展
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

3. 打开 **系统设置 › 通用 › 登录项与扩展 › 快速查看（Quick Look）**，勾选 **`AppLook Preview`** 与 **`AppLook Thumbnail`**。
4. 若旧缓存未刷新，可执行：
   ```bash
   qlmanage -r && qlmanage -r cache
   ```

> **自定义样式**：在 `~/Library/Containers/com.applook.AppLook.QLPreview/Data/Documents/custom.css` 放置 CSS 文件即可自定义预览主题。

---

### Windows（适配 RustyFiles Windows 版与资源管理器）

RustyFiles Windows 版原生支持通过管道对接 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。

**环境要求**：Rust (`cargo`)、.NET SDK（8.0+，含 .NET Framework 4.6.2 目标包）。

```powershell
# 1. 编译 applook_core.dll 与 WPF 插件并打包为 .qlplugin（可选 -Arch x64 | arm64 | both）
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

2. 确保已安装并运行 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。
3. 选中 `windows\dist\QuickLook.Plugin.AppLook.qlplugin`，按 <kbd>空格</kbd> 点击 **Install** 并重启 QuickLook。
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
