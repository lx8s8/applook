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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>モバイル・デスクトップ・コンソールゲームパッケージ向け <kbd>Space</kbd> クイックプレビュー＆アイコンサムネイル拡張。</b><br>
  単一のピュア Rust コアで <b>14 言語対応</b>・<b>macOS</b>・<b>Windows</b>・<b>Linux</b> の 3 プラットフォームに対応。<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>、macOS Finder、Windows エクスプローラー、Linux ファイルマネージャー（Nautilus / Dolphin / Thunar / Nemo）でそのまま動作します。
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

## 対応フォーマット（30+）

| プラットフォーム | 拡張子 | 解析内容 |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | アプリ名・パッケージ ID、バージョン、SDK、**容量内訳バー**、ABI タブ切替 `.so`＆**Android 15+ 16KB ページアラインメント**、**オフライン LibChecker-Rules 3,000+（クリックで詳細モーダル表示）**、コンポーネント＆`exported`、**権限リスク分類＆オフライン検索**、**APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509 証明書と SHA-256/SHA-1/MD5 コピー**、**Adaptive Icon 合成＆`<vector>` SVG ラスタライズ**、AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | アプリ名・Bundle ID、バージョン、容量内訳、**Mach-O 静的診断（アーキテクチャ・FairPlay 暗号化・PIE・Swift/ObjC・依存 dylib）**、`Frameworks`/`PlugIns`/`Watch`、**iOS 17+ `PrivacyInfo.xcprivacy`**、権限リスク分類、**CgBI PNG＆`Assets.car` (BOM/LZFSE) アイコン抽出**、プロビジョニング＆証明書、**macOS XAR `.pkg`（`Distribution`/`PackageInfo`/インストールスクリプト監査・署名証明書）** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA メタデータ、**バイナリ `resources.index` (RestoolV2) による実アプリ名解決**、`.app` バンドル＆`.hsp` 共有モジュール、権限・ELF `.so`・アイコン |
| **Linux / iOS Tweak** | `.deb` | ピュア Rust `ar` + `tar` (`gz`/`xz`/`zst`)：`control` メタデータ、依存関係＆スクリプト警告、**iOS 脱獄 Tweak 検出（MobileSubstrate / Rootless `/var/jb`、`.dylib`＆`.plist` フィルタ）** |
| **Windows / パッケージ** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | パッケージ名、発行元、バージョン、アーキテクチャ、対象 OS、Capabilities、容量内訳、ロゴアイコン |
| **コンソールゲーム** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), ゲーム `.iso` (PS2/PS3/Xbox 360), 展開フォルダ (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **マジックバイトによる `.pkg`/`.iso` 自動判別**（通常 OS ISO には干渉せず）、**2 カラムカバー＋5 タブ専用画面（Info / Files / Images / Trophies / Details）**、PS4/PS5 トロフィー ESFM 復号＆アイコン復元、PS5 `.ffpfsc` ブロック読込、Switch `.nsp`/`.xci`（`prod.keys` による `.cnmt.nca` 解析対応）、1200×630 共有カード PNG 出力＆一括リネーム |

## v0.4.0 主な機能

- **コンソールゲーム完全対応**：PS5/PS4/PS3/PS2・Switch・Wii U NUS・Xbox 360 をピュア Rust でオフライン解析し、カバーアート、トロフィー復号、ギャラリー、共有カード出力を提供。
- **Linux フルサポート（GTK/WebKit 依存ゼロ）**：単一バイナリ `applook-linux` で freedesktop サムネイル生成（Nautilus / Dolphin / Thunar / Nemo / RustyFiles）とローカルループバック・プレビューワークベンチを提供。
- **一括クリーンリネーム＆ロールバックログ**：テンプレート指定（`{title} [{tid}] [v{version}]`）と JSONL 復元ログに対応。
- **自動アップデート機能（macOS &amp; Windows）**：GitHub Releases チェック、`SHA256SUMS.txt` 検証、ワンクリック更新＆再起動。
- **クロスプラットフォーム品質向上**：macOS の切替時ホワイトフラッシュ・下部余白を完全解消、Windows 高 DPI 環境の角丸崩れを修正。詳細は [CHANGELOG.md](CHANGELOG.md) を参照。

---

## ワンラインインストール

### macOS（RustyFiles macOS 版 &amp; Finder）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

または [GitHub Releases](https://github.com/lx8s8/applook/releases) から **`AppLook-macOS-universal.dmg`** をダウンロードし、**`Install & Enable Quick Look.command`** をダブルクリックしてください（ソースビルド：`./macos/scripts/build.sh --install`）。

### Windows（RustyFiles Windows 版 &amp; エクスプローラー）

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

`QuickLook.Plugin.AppLook.qlplugin` の導入と Windows サムネイル拡張（HKCU）の登録を自動で行います。**RustyFiles** の **Settings › DirectLook › Space opens QuickLook** を有効にしてください。

### Linux（管理者権限不要、`x86_64` &amp; `arm64`）

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

`~/.local` にバイナリ・MIME・freedesktop サムネイル生成器・Dolphin 右クリックメニューを導入します（ソースビルド：`--from-source`、アンインストール：`--uninstall`）。

---

## CLI デバッグ＆テスト

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## ライセンス

[MIT](LICENSE)
