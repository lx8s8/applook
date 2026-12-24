<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <b>Deutsch</b> ·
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
  <b>Sofortige <kbd>Leertaste</kbd>-Vorschau und App-Icon-Miniaturansichten für mobile und Desktop-App-Pakete.</b><br>
  Ein reiner Rust-Kern für native Quick-Look-Erweiterungen unter <b>macOS</b> und <b>Windows</b>.<br>
  Nahtlos kompatibel mit <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder und Windows Explorer.
</p>

---

## Unterstützte Formate

| Plattform | Erweiterungen | Extrahierte Informationen |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | App-Name, Paket-ID, Version/Build, min/target/compile SDK, ABIs, Berechtigungen, Features, Launcher-Activity &amp; Komponentenanzahl, `debuggable`-Warnung, Signaturschemata (`v1`/`v2`/`v3`/`v3.1`) &amp; X.509-Zertifikate (SHA-256), AAB-Protobuf-Manifest &amp; dynamische Module, Split-APKs, Icons |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | App-Name, Bundle-ID, Version/Build, Mindest-OS, SDK, Gerätefamilien, Extension-Point, **automatische iOS-CgBI-PNG-Dekodierung**, `embedded.mobileprovision` (Profiltyp, Team, UUID, Ablaufstatus, Geräte, Entwicklerzertifikate), Entitlements, ATS, `iTunesMetadata.plist`, Archivnotizen, Sprachen |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) &amp; FA (`config.json`) Paketname, Version, API-Level, Modultyp, Berechtigungen, ABIs &amp; Icon |
| **Windows &amp; Pakete** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Paketname, Herausgeber, Version, Architekturen, Ziel-OS, Capabilities, Logo &amp; Beschreibung |

---

## Build &amp; Installation

### macOS (RustyFiles macOS &amp; Finder)

Voraussetzungen: Rust (`cargo`), Xcode und `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

Aktivieren Sie anschließend **AppLook Preview** und **AppLook Thumbnail** unter **Systemeinstellungen › Allgemein › Anmeldeobjekte &amp; Erweiterungen › Übersicht (Quick Look)**.

### Windows (RustyFiles Windows &amp; Explorer)

Voraussetzungen: Rust (`cargo`) und .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. Installieren und starten Sie [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. Wählen Sie `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, drücken Sie die <kbd>Leertaste</kbd>, klicken Sie auf **Install** und starten Sie QuickLook neu.
3. Aktivieren Sie in **RustyFiles** die Option **Settings › DirectLook › Space opens QuickLook**.

---

## CLI &amp; Tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Lizenz

[MIT](LICENSE)
