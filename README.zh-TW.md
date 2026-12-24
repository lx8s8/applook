<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <b>繁體中文</b> ·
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
  <b>行動與桌面應用程式安裝包 <kbd>空白鍵</kbd> 快速預覽與圖示縮圖外掛。</b><br>
  單一純 Rust 核心解析引擎，同時支援 <b>macOS</b> 與 <b>Windows</b> 原生快速預覽擴充。<br>
  無縫搭配 <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS Finder 與 Windows 檔案總管使用。
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## 支援格式

| 生態系 | 支援副檔名 | 解析與顯示內容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | 應用名稱、套件 ID、版本號/Build、minSdk / targetSdk / compileSdk、ABI 架構、權限清單、必需/選用特性、Launcher Activity 與元件統計、`debuggable` 警告、簽章方案（`v1`/`v2`/`v3`/`v3.1`）與 X.509 憑證指紋（SHA-256）、AAB Protobuf 清單與動態模組、分包列表、高密度與 Adaptive 圖示 |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | 應用名稱、Bundle ID、版本/建置號、最低系統、SDK、裝置類型、擴充點、**自動解碼 iOS CgBI PNG 圖示**、`embedded.mobileprovision`（Profile 類型、Team、UUID、到期狀態、裝置清單、開發者 X.509 憑證）、Entitlements、ATS、`iTunesMetadata.plist`、Archive 備註與語系 |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) 與 FA (`config.json`) 套件名、版本、API 等級、模組類型、裝置類型、權限、ABI 與圖示 |
| **Windows / 套件** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 套件名稱、發佈者、版本、架構、目標系統版本、Capabilities、Logo 圖示與說明 |

---

## 編譯與安裝

### macOS（支援 RustyFiles macOS 版與 Finder）

需先安裝 Rust (`cargo`)、Xcode 與 `xcodegen`（`brew install xcodegen`）。

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

接著前往 **系統設定 › 一般 › 登入項目與延伸功能 › 快速查看**，勾選 **`AppLook Preview`** 與 **`AppLook Thumbnail`**。如需重整快取可執行 `qlmanage -r && qlmanage -r cache`。

### Windows（支援 RustyFiles Windows 版與檔案總管）

需先安裝 Rust (`cargo`) 與 .NET SDK（8.0+）。

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. 安裝並執行 [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook)。
2. 選取 `windows\dist\QuickLook.Plugin.AppLook.qlplugin`，按下 <kbd>空白鍵</kbd> 點擊 **Install** 並重新啟動 QuickLook。
3. 在 **RustyFiles** 開啟 **Settings › DirectLook › Space opens QuickLook**。

---

## 指令列除錯與測試

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## 授權條款

[MIT](LICENSE)
