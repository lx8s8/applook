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
  <b>Sofortige <kbd>Leertaste</kbd>-Vorschau &amp; App-Icon-Thumbnails für mobile und Desktop-Pakete.</b><br>
  Ein reiner Rust-Kern mit <b>14 integrierten Sprachen</b> für <b>macOS</b> und <b>Windows</b>.<br>
  Nahtlos kompatibel mit <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder und Windows-Explorer.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Unterstützte Formate (21+)

| Plattform | Erweiterungen | Analysierte Details |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | App-Name, Paket-ID, Version, SDK, **Paketgrößen-Aufschlüsselung**, ABI-Tabs für `.so` inkl. **Android 15+ 16-KB-Ausrichtung**, **3.000+ Offline-LibChecker-Regeln mit klickbaren Detail-Modals**, Komponenten &amp; `exported`, **Risikostufen-Berechtigungen &amp; Live-Suche**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509-Zertifikate mit SHA-256/SHA-1/MD5-Kopie**, **Adaptive-Icon-Compositing &amp; `<vector>`-Rasterung**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | App-Name, Bundle-ID, Version, Größenaufschlüsselung, **Mach-O Checksec (Architekturen, FairPlay, PIE, Swift/ObjC, Dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI-PNG &amp; `Assets.car` (BOM/LZFSE) Icon-Extraktion**, Provisioning-Profile &amp; Zertifikate, **macOS XAR `.pkg` (`Distribution`/`PackageInfo`/Installationsskript-Audit &amp; Signatur)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA-Metadaten, **echter App-Name über binäre `resources.index` (RestoolV2)**, `.app`-Bundles &amp; `.hsp`-Module, Berechtigungen, ELF `.so` &amp; Icon |
| **Linux / iOS Tweak** | `.deb` | Reiner Rust-`ar`+`tar`-Parser (`gz`/`xz`/`zst`): `control`-Metadaten, Abhängigkeiten, Skript-Warnungen, **iOS-Tweak-Erkennung (`MobileSubstrate` &amp; Rootless `/var/jb`, `.dylib` &amp; `.plist`-Filter)** |
| **Windows &amp; Pakete** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Name, Herausgeber, Version, Architekturen, Ziel-OS, Capabilities, Größenaufschlüsselung &amp; Logo |

## Highlights in v0.3.0

- **Zwei-Paket-Diff-Modus**: Zwei Pakete ins Fenster ziehen (oder **Diff…** / `applook-cli --diff old new`), um Größenänderungen, Signaturwechsel-Warnungen sowie hinzugefügte/entfernte Berechtigungen, SDKs, `.so`-Bibliotheken und `exported`-Komponenten zu vergleichen.
- **Schnellaktionen**: Ein-Klick-Kopie für Zertifikats-Fingerabdrücke &amp; Datei-SHA-256; Export als `.png`-Icon, `.md`-Audit-Bericht oder `.json`; Ein-Klick-**ADB Install** unter macOS.
- **Windows-Explorer / RustyFiles Thumbnails**: Admin-freie HKCU-COM-Erweiterung (`applook_thumb.dll`) mit abgerundeten App-Icons und Format-Badges.

---

## Ein-Zeilen-Installation

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

Oder **`AppLook-macOS-universal.dmg`** aus den [GitHub Releases](https://github.com/lx8s8/applook/releases) laden und **`Install & Enable Quick Look.command`** ausführen (Quellcode-Build: `./macos/scripts/build.sh --install`).

### Windows (RustyFiles &amp; Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

Installiert `QuickLook.Plugin.AppLook.qlplugin` und registriert optional automatisch die Windows-Thumbnail-Erweiterung (HKCU). In **RustyFiles** unter **Settings › DirectLook › Space opens QuickLook** aktivieren.

---

## CLI &amp; Tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Lizenz

[MIT](LICENSE)
