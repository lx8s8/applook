<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
  <b>Français</b> ·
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
  <b>Aperçu instantané via <kbd>Espace</kbd> et miniatures d'icônes pour paquets mobiles et desktop.</b><br>
  Un moteur pur Rust avec <b>14 langues intégrées</b> pour <b>macOS</b> et <b>Windows</b>.<br>
  Conçu pour <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, le Finder macOS et l'Explorateur Windows.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Formats pris en charge (21+)

| Plateforme | Extensions | Détails extraits |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nom, ID du paquet, version, SDK, **barre de répartition de taille**, onglets ABI pour `.so` + **alignement 16 Ko (Android 15+)**, **3 000+ règles LibChecker hors ligne avec fenêtres détaillées**, composants &amp; `exported`, **permissions classées par risque &amp; filtre instantané**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) avec copie SHA-256/SHA-1/MD5**, **composition Adaptive Icon &amp; rastérisation `<vector>`**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nom, Bundle ID, version, répartition de taille, **audit Mach-O (architectures, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **décodage CgBI PNG &amp; extraction `Assets.car` (BOM/LZFSE)**, profils &amp; certificats, **`.pkg` XAR macOS (`Distribution`/`PackageInfo`/audit de scripts &amp; signature)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Métadonnées Stage/FA, **nom réel via `resources.index` binaire (RestoolV2)**, paquets `.app` &amp; `.hsp`, permissions, ELF `.so` et icône |
| **Linux / iOS Tweak** | `.deb` | Parseur pur Rust `ar` + `tar` (`gz`/`xz`/`zst`) : métadonnées `control`, dépendances, alerte de scripts, **détection de tweaks iOS (`MobileSubstrate` &amp; Rootless `/var/jb`, `.dylib` et filtres `.plist`)** |
| **Windows &amp; Paquets** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nom, éditeur, version, architectures, capacités, répartition de taille et logo |

## Nouveautés v0.3.0

- **Mode Diff (comparaison de 2 paquets)** : Glissez deux fichiers dans la fenêtre (ou **Diff…** / `applook-cli --diff old new`) pour comparer taille, certificats, permissions, SDK, `.so` et composants `exported`.
- **Actions rapides** : Copie en un clic des empreintes SHA-256/SHA-1/MD5 ; export d'icône `.png`, rapport `.md` ou `.json` ; **ADB Install** en un clic sur macOS.
- **Miniatures Windows Explorer / RustyFiles** : Extension COM HKCU sans droits administrateur (`applook_thumb.dll`) avec icônes arrondies et badge de format.

---

## Installation en une ligne

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

Ou téléchargez **`AppLook-macOS-universal.dmg`** depuis [GitHub Releases](https://github.com/lx8s8/applook/releases) et double-cliquez sur **`Install & Enable Quick Look.command`** (compilation : `./macos/scripts/build.sh --install`).

### Windows (RustyFiles &amp; Explorateur)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

Installe `QuickLook.Plugin.AppLook.qlplugin` et enregistre l'extension de miniatures Windows (HKCU). Dans **RustyFiles**, activez **Settings › DirectLook › Space opens QuickLook**.

---

## CLI et tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Licence

[MIT](LICENSE)
