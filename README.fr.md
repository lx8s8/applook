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
  <b>Aperçu instantané avec <kbd>Espace</kbd> et vignettes d'icônes pour les paquets d'applications mobiles et bureau.</b><br>
  Un noyau 100 % Rust alimentant les extensions natives Quick Look pour <b>macOS</b> et <b>Windows</b>.<br>
  Conçu pour fonctionner directement avec <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder et l'Explorateur Windows.
</p>

---

## Formats pris en charge

| Plateforme | Extensions | Informations extraites |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | Nom, ID du paquet, version/code, min/target/compile SDK, ABIs, permissions, fonctionnalités, Launcher Activity et composants, alerte `debuggable`, signatures (`v1`/`v2`/`v3`/`v3.1`) et certificats X.509 (SHA-256), manifeste Protobuf AAB et modules dynamiques, APK découpés, icônes |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | Nom, Bundle ID, version/build, OS minimal, SDK, appareils, point d'extension, **décodage automatique des PNG CgBI iOS**, `embedded.mobileprovision` (type, équipe, UUID, expiration, appareils, certificats), Entitlements, ATS, `iTunesMetadata.plist`, notes d'archive, langues |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) et FA (`config.json`), nom, version, niveau d'API, type de module, permissions, ABIs et icône |
| **Windows &amp; Paquets** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nom, éditeur, version, architectures, versions d'OS, capacités, logo et description |

---

## Compilation et installation

### macOS (RustyFiles macOS &amp; Finder)

Prérequis : Rust (`cargo`), Xcode et `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

Activez **AppLook Preview** et **AppLook Thumbnail** dans **Réglages Système › Général › Ouverture et extensions › Coup d'œil**.

### Windows (RustyFiles Windows &amp; Explorateur)

Prérequis : Rust (`cargo`) et .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. Installez et lancez [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. Sélectionnez `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, appuyez sur <kbd>Espace</kbd>, cliquez sur **Install** et redémarrez QuickLook.
3. Dans **RustyFiles**, activez **Settings › DirectLook › Space opens QuickLook**.

---

## CLI et tests

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Licence

[MIT](LICENSE)
