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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>行動應用、桌面安裝包與主機遊戲包 <kbd>空白鍵</kbd> 快速預覽與圖示縮圖工具。</b><br>
  單一純 Rust 核心解析引擎，內建 <b>14 國介面語言</b>，同時支援 <b>macOS</b>、<b>Windows</b> 與 <b>Linux</b>。<br>
  無縫搭配 <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS Finder、Windows 檔案總管與 Linux 檔案管理員（Nautilus / Dolphin / Thunar / Nemo）。
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Linux x86_64 & ARM64" src="https://img.shields.io/badge/Linux-x86__64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## 支援格式（30+）

| 生態系 | 支援副檔名 | 解析與顯示內容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | 應用名稱、套件 ID、版本與 SDK、**體積構成條**、原生函式庫 (`.so`) 分類與 **Android 15+ 16KB 頁對齊**、**內建 3,000+ 離線 SDK/框架規則（點擊看詳情）**、四大元件與 `exported`、**權限風險分級與搜尋**、**簽章憑證 (`v1`–`v3.1`) 與雜湊一鍵複製**、**自適應與向量圖示算繪**、AAR 結構分析 |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | 應用名稱、Bundle ID、版本、體積構成、**可執行檔分析（架構、加密狀態、PIE、Swift/ObjC、動態庫）**、內嵌擴充與 Watch 應用、**iOS 隱私權清單 (`PrivacyInfo`)**、權限分級、**高清圖示擷取（CgBI 與 `Assets.car`）**、描述檔與憑證、**macOS `.pkg` 元件、安裝腳本提示與憑證** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA 套件資訊、**自動解析真實應用名稱**、`.app` 整包與 `.hsp` 共享包、權限分級、原生函式庫與圖示 |
| **Linux / 越獄外掛** | `.deb` | 套件資訊、相依套件與腳本警示；**自動辨識 iOS 越獄外掛（注入目標與動態庫資訊）** |
| **Windows / 套件** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 套件名稱、發佈者、版本、架構、目標系統、權限能力、體積構成與圖示 |
| **主機遊戲包** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), 遊戲 `.iso` (PS2/PS3/Xbox 360), 解包目錄 (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **自動區分 macOS 與 PlayStation `.pkg`（不干擾一般系統 `.iso`）**、**雙欄封面檢視（概覽 / 檔案 / 圖集 / 獎盃 / 參數）**、PS4/PS5 獎盃與圖示解析、支援 PS5 壓縮映像 (`.ffpfsc`)、Switch `.nsp`/`.xci`（可匯入自備 `prod.keys` 解析封面與標題）、匯出分享圖、批次重命名與復原 |

## v0.4.0 核心亮點

- **主機遊戲全格式預覽**：離線支援 PS5/PS4/PS3/PS2、Nintendo Switch、Wii U 與 Xbox 360，提供雙欄封面、獎盃與圖集檢視及分享圖匯出。
- **Linux 完整支援**：單一獨立執行檔 `applook-linux`（免安裝額外桌面函式庫），同時提供檔案管理員縮圖（Nautilus / Dolphin / Thunar / Nemo / RustyFiles）與輕量預覽視窗（方向鍵切換、對比、重命名/復原與匯出）。
- **批次重命名與一鍵還原**：支援自訂範本（`{title} [{tid}] [v{version}]`）並自動記錄日誌，隨時復原。
- **自動檢查更新（macOS &amp; Windows）**：定期檢查 GitHub Releases 新版、驗證檔案完整性並一鍵更新重啟。
- **視覺打磨與雙包對比**：消除 macOS 切換預覽時的閃白與底部留白；修復 Windows 高分屏圓角顯示異常；支援雙包對比、匯出 PNG/Markdown/JSON 與 ADB 安裝。詳見 [CHANGELOG.md](CHANGELOG.md)。

---

## 一鍵安裝與使用

### macOS（支援 RustyFiles macOS 版與 Finder）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

或至 [GitHub Releases](https://github.com/lx8s8/applook/releases) 下載 **`AppLook-macOS-universal.dmg`**，雙擊內附的 **`Install & Enable Quick Look.command`** 自動安裝並啟用 Quick Look 雙擴充（或從原始碼執行 `./macos/scripts/build.sh --install`）。

### Windows（支援 RustyFiles Windows 版與檔案總管）

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

自動安裝 `QuickLook.Plugin.AppLook.qlplugin` 並免管理員註冊 Windows 檔案總管縮圖擴充（`-SkipThumbnails` 可略過），於 **RustyFiles** 開啟 **Settings › DirectLook › Space opens QuickLook** 即可生效。

### Linux（免 root，`x86_64` &amp; `arm64`）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

自動安裝至 `~/.local` 並註冊 MIME、freedesktop 縮圖器、開啟方式與 KDE Dolphin 右鍵選單（原始碼安裝：`bash scripts/install-linux.sh --from-source`；卸載：`--uninstall`）。

---

## 指令列除錯與測試

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## 授權條款

[MIT](LICENSE)
