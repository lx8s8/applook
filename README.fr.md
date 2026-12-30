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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Aperçu instantané via <kbd>Espace</kbd> et miniatures d'icônes pour paquets mobiles, bureau et jeux console.</b><br>
  Un moteur unique en Rust pur avec <b>14 langues intégrées</b> pour <b>macOS</b>, <b>Windows</b> et <b>Linux</b>.<br>
  Fonctionne avec <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, l'Explorateur Windows et les gestionnaires Linux (Nautilus / Dolphin / Thunar / Nemo).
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

## Formats pris en charge (30+)

| Plateforme | Extensions | Détails extraits |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nom, ID, version, SDK, **répartition de taille**, onglets ABI `.so` &amp; **alignement 16 Ko (Android 15+)**, **3 000+ règles LibChecker hors ligne**, composants &amp; `exported`, **permissions par risque**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons &amp; `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nom, Bundle ID, version, **audit Mach-O (architectures, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG &amp; `Assets.car` (BOM/LZFSE)**, profils, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Métadonnées Stage/FA, **nom réel via `resources.index` (RestoolV2)**, `.app`/`.hsp`, permissions, ELF `.so` et icône |
| **Linux / Tweak iOS** | `.deb` | Parseur `ar`+`tar` (`gz`/`xz`/`zst`) en Rust pur, `control`, **détection des Tweaks Jailbreak (`MobileSubstrate` &amp; Rootless `/var/jb`)** |
| **Windows / Paquets** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nom, éditeur, version, architectures, OS cible, Capabilities, répartition et logo |
| **Jeux console** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), `.iso` de jeux (PS2/PS3/Xbox 360), dossiers extraits (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Détection par octets magiques sur `.pkg` &amp; `.iso`** (les ISO système classiques sont ignorées), **vue 2 colonnes + 5 onglets (Info / Files / Images / Trophies / Details)**, déchiffrement trophées PS4/PS5 (ESFM), Switch `.nsp`/`.xci` (`prod.keys`), carte PNG 1200×630 et renommage par lot |

## Nouveautés de la v0.4.0

- **Inspecteur de jeux console** : Prise en charge hors ligne complète PS5/PS4/PS3/PS2, Switch, Wii U NUS et Xbox 360 (jaquette, trophées, galerie et carte de partage).
- **Support complet de Linux (zéro dépendance GTK/WebKit)** : Binaire unique `applook-linux` combinant thumbnailer freedesktop (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) et fenêtre d'aperçu locale sans scintillement.
- **Renommage par lot &amp; annulation** : Modèles personnalisables (`{title} [{tid}] [v{version}]`) avec journal JSONL de restauration.
- **Mise à jour automatique intégrée (macOS &amp; Windows)** : Vérification GitHub Releases avec contrôle `SHA256SUMS.txt` et installation en un clic.
- **Finitions visuelles &amp; Diff** : Suppression des flashs blancs sur macOS, coins arrondis nets sur Windows HiDPI et comparaison Diff. Voir [CHANGELOG.md](CHANGELOG.md).

---

## Installation en une ligne

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles &amp; Explorateur)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (sans root, `x86_64` &amp; `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Compilation depuis les sources : `bash scripts/install-linux.sh --from-source` · Désinstallation : `--uninstall`.

---

## CLI et tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Licence

[MIT](LICENSE)
