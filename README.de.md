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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Sofortige <kbd>Leertasten</kbd>-Vorschau &amp; Icon-Vorschaubilder für Mobil-, Desktop- und Konsolenspiel-Pakete.</b><br>
  Ein reiner Rust-Kern mit <b>14 integrierten UI-Sprachen</b> für <b>macOS</b>, <b>Windows</b> und <b>Linux</b>.<br>
  Nahtlos kompatibel mit <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows-Explorer und Linux-Dateimanagern (Nautilus / Dolphin / Thunar / Nemo).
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

## Unterstützte Formate (30+)

| Plattform | Dateiendungen | Extrahierte Details |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | App-Name, Paket-ID, Version, SDKs, **Größenaufschlüsselung**, ABI-Tabs für `.so` inkl. **Android 15+ 16-KB-Alignment**, **3.000+ Offline-LibChecker-Regeln**, Komponenten &amp; `exported`, **Berechtigungen mit Risikostufen &amp; Live-Suche**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509-Zertifikate**, **Adaptive Icons &amp; `<vector>`-Rasterung**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | App-Name, Bundle-ID, Version, **Mach-O-Checksec (Architekturen, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI-PNG &amp; `Assets.car` (BOM/LZFSE)**, Provisioning-Profile, **macOS XAR `.pkg`-Audit &amp; Zertifikate** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA-Metadaten, **echte App-Namen aus binärer `resources.index` (RestoolV2)**, `.app`/`.hsp`, Berechtigungen, ELF `.so` &amp; Icon |
| **Linux / iOS Tweak** | `.deb` | Reiner Rust `ar`+`tar`-Parser (`gz`/`xz`/`zst`), `control`-Metadaten, **iOS-Jailbreak-Tweak-Erkennung (`MobileSubstrate` &amp; Rootless `/var/jb`)** |
| **Windows / Pakete** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Paketname, Herausgeber, Version, Architekturen, Ziel-OS, Capabilities, Größenaufschlüsselung &amp; Logo |
| **Konsolenspiele** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), Spiel-`.iso` (PS2/PS3/Xbox 360), entpackte Ordner (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Automatische Unterscheidung von macOS- &amp; PlayStation-`.pkg`** (normale OS-ISOs bleiben unberührt), **Zweispalten-Cover + 5 Tabs (Info / Dateien / Bilder / Trophäen / Details)**, PS4/PS5-Trophäen &amp; Icons, Switch `.nsp`/`.xci` (inkl. `prod.keys`), Share-Card-PNG &amp; Stapel-Umbenennung |

## Highlights in v0.4.0

- **Konsolenspiel-Inspektor**: Vollständige Offline-Analyse für PS5/PS4/PS3/PS2, Nintendo Switch, Wii U und Xbox 360 inkl. Trophäen, Bildergalerie und Share-Card-Export.
- **Vollständige Linux-Unterstützung**: Einzelne Rust-Binärdatei `applook-linux` (ohne zusätzliche GUI-Abhängigkeiten) als Dateimanager-Thumbnailer (Nautilus / Dolphin / Thunar / Nemo / RustyFiles) und leichtgewichtiges lokales Vorschaufenster.
- **Stapel-Umbenennung &amp; Rückgängig-Protokoll**: Frei konfigurierbare Vorlagen (`{title} [{tid}] [v{version}]`) mit automatischem JSON-Verlauf zum Rückgängigmachen.
- **Integrierter Auto-Updater (macOS &amp; Windows)**: GitHub-Releases-Prüfung mit `SHA256SUMS.txt`-Verifikation und Ein-Klick-Update.
- **Visueller Feinschliff &amp; Diff**: Flimmerfreier macOS-Dual-WebView-Wechsel, behobene Windows-HiDPI-Ecken sowie 2-Paket-Diff und Export (PNG/MD/JSON). Vollständiges Protokoll in [CHANGELOG.md](CHANGELOG.md).

---

## Einzeiler-Installation

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles &amp; Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (ohne Root, `x86_64` &amp; `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Quellcode-Installation: `bash scripts/install-linux.sh --from-source` · Deinstallation: `--uninstall`.

---

## CLI &amp; Tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Lizenz

[MIT](LICENSE)
