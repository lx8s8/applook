<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <b>日本語</b> ·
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
  <b>モバイル・デスクトップ向けアプリパッケージの <kbd>Space</kbd> クイックプレビュー＆アイコンサムネイル拡張。</b><br>
  単一のピュア Rust コアで <b>macOS</b> と <b>Windows</b> の両方に対応。<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS Finder、Windows エクスプローラーでそのまま動作します。
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## 対応フォーマット

| プラットフォーム | 拡張子 | 解析内容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | アプリ名・パッケージ ID、バージョン、min/target/compile SDK、ABI、権限、機能、Launcher Activity とコンポーネント数、`debuggable` 警告、署名方式 (`v1`/`v2`/`v3`/`v3.1`) と X.509 証明書 (SHA-256)、AAB Protobuf マニフェスト・動的モジュール、スプリット APK 一覧、アイコン |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | アプリ名・Bundle ID、バージョン、最小 OS、SDK、対応デバイス、拡張ポイント、**iOS 独自 CgBI PNG アイコンの自動デコード**、`embedded.mobileprovision`（タイプ・チーム・有効期限・端末・開発者証明書）、Entitlements、ATS、`iTunesMetadata.plist`、アーカイブメモ、対応言語 |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`)・FA (`config.json`) バンドル名、バージョン、API レベル、モジュール種別、権限、ABI、アイコン |
| **Windows / パッケージ** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | パッケージ名、発行元、バージョン、アーキテクチャ、対象 OS、Capabilities、ロゴアイコン、説明 |

---

## ビルドとインストール

### macOS（RustyFiles macOS 版 &amp; Finder 対応）

前提ツール：Rust (`cargo`)、Xcode、`xcodegen`（`brew install xcodegen`）。

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

**システム設定 › 一般 › ログイン項目と機能拡張 › クイックルック** で **`AppLook Preview`** と **`AppLook Thumbnail`** を有効化してください（キャッシュ更新：`qlmanage -r && qlmanage -r cache`）。

### Windows（RustyFiles Windows 版 &amp; エクスプローラー対応）

前提ツール：Rust (`cargo`)、.NET SDK (8.0+)。

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) を起動した状態で `windows\dist\QuickLook.Plugin.AppLook.qlplugin` を選択し、<kbd>Space</kbd> を押して **Install** をクリックして再起動します。
2. **RustyFiles** の **Settings › DirectLook › Space opens QuickLook** を有効にしてください。

---

## CLI デバッグ＆テスト

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## ライセンス

[MIT](LICENSE)
