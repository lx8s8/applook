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
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | 應用名稱、套件 ID、版本號、min/target/compile SDK、**封包體積構成條**、架構 Tab 切換 `.so` 與 **Android 15+ 16KB 頁對齊**、**離線內建 3,000+ LibChecker-Rules（點擊檢視中英庫詳情）**、四大元件與 `exported`、**風險分級權限與離線即時搜尋**、**APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) 憑證與 SHA-256/SHA-1/MD5 一鍵複製**、**Adaptive Icon 合成與 `<vector>` 向量點陣化**、AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | 應用名稱、Bundle ID、版本、體積構成、**Mach-O 安全體檢（架構切片、FairPlay 加密/砸殼、PIE、Swift/ObjC、連結庫）**、內嵌 `Frameworks`/`PlugIns`/`Watch`、**iOS 17+ `PrivacyInfo.xcprivacy`**、風險分級權限、**CgBI PNG 與 `Assets.car` (BOM/LZFSE) 圖示提取**、描述檔與憑證、**macOS XAR `.pkg`（`Distribution`/`PackageInfo`/安裝腳本審計與簽章憑證）** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA 套件資訊、**透過二進位 `resources.index` (RestoolV2) 解析真實應用名稱**、`.app` 整包與 `.hsp` 共享包、權限分級、ELF `.so` 與圖示 |
| **Linux / 越獄外掛** | `.deb` | 純 Rust `ar` + `tar` (`gz`/`xz`/`zst`)：`control` 中繼資料、相依套件與腳本警示、**iOS 越獄 Tweak 辨識（MobileSubstrate &amp; Rootless `/var/jb`、`.dylib` 與 `.plist` 注入目標）** |
| **Windows / 套件** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | 套件名稱、發佈者、版本、架構、目標系統、Capabilities、體積構成與 Logo 圖示 |
| **主機遊戲包** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), 遊戲 `.iso` (PS2/PS3/Xbox 360), 解包目錄 (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **檔案頭魔數精準區分 `.pkg` 與 `.iso`**（不干擾一般系統光碟映像）、**雙欄氛圍封面 + 5 分頁工作台（概覽 / 檔案 / 圖集 / 獎盃 / 原始參數）**、PS4/PS5 獎盃 ESFM 解密與圖示還原、PS5 `.ffpfsc` 區塊串流、Switch `.nsp`/`.xci`（支援自備 `prod.keys` 解密二進位 `.cnmt.nca`）、離線 1200×630 分享卡片 PNG 匯出與規範重新命名 |

## v0.4.0 核心亮點

- **主機遊戲全格式深度預覽**：純 Rust 離線支援 PS5/PS4/PS3/PS2、Nintendo Switch、Wii U NUS 與 Xbox 360，內建雙欄氛圍封面、獎盃解密、圖集畫廊與分享卡片匯出。
- **Linux 全端支援（零 GTK/WebKit 相依）**：單一純 Rust 二進位 `applook-linux`，同時提供 freedesktop 縮圖器（Nautilus / Dolphin / Thunar / Nemo / RustyFiles）與本機迴圈零白閃預覽工作台（方向鍵切換、Diff、重命名/復原與匯出）。
- **批次規範重命名與一鍵還原**：支援自訂模板（`{title} [{tid}] [v{version}]`）與自動 JSONL 回滾日誌。
- **內建自動檢查與下載更新（macOS &amp; Windows）**：自動檢測 GitHub Releases、驗證 `SHA256SUMS.txt` 並一鍵下載安裝重啟。
- **雙包對比與全端視覺打磨**：macOS 雙 WebView 離屏切換消除白閃與底部留白；修復 Windows 高 DPI 圓角截斷瑕疵；支援 Diff、匯出 PNG/Markdown/JSON 與 ADB 安裝。詳見 [CHANGELOG.md](CHANGELOG.md)。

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
