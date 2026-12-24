<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <b>Español</b> ·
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
  <b>Vista previa instantánea con <kbd>Espacio</kbd> y miniaturas de iconos para paquetes de aplicaciones móviles y de escritorio.</b><br>
  Un núcleo puro en Rust para extensiones nativas de Quick Look en <b>macOS</b> y <b>Windows</b>.<br>
  Compatible con <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder y el Explorador de Windows.
</p>

---

## Formatos compatibles

| Plataforma | Extensiones | Información extraída |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | Nombre, ID de paquete, versión/código, min/target/compile SDK, ABIs, permisos, funciones, Launcher Activity y componentes, alerta `debuggable`, esquemas de firma (`v1`/`v2`/`v3`/`v3.1`) y certificados X.509 (SHA-256), manifiesto Protobuf de AAB y módulos dinámicos, APKs divididos e iconos |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | Nombre, Bundle ID, versión/build, OS mínimo, SDK, dispositivos, tipo de extensión, **decodificación automática de PNG CgBI de iOS**, `embedded.mobileprovision` (tipo, equipo, UUID, caducidad, dispositivos, certificados X.509), Entitlements, ATS, `iTunesMetadata.plist`, notas de archivo e idiomas |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) y FA (`config.json`), nombre, versión, nivel de API, tipo de módulo, permisos, ABIs e icono |
| **Windows y paquetes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nombre, editor, versión, arquitecturas, versiones de OS, capacidades, logo y descripción |

---

## Compilación e instalación

### macOS (RustyFiles macOS y Finder)

Requisitos: Rust (`cargo`), Xcode y `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

Active **AppLook Preview** y **AppLook Thumbnail** en **Ajustes del Sistema › General › Ítems de inicio y extensiones › Vista Rápida**.

### Windows (RustyFiles Windows y Explorador)

Requisitos: Rust (`cargo`) y .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. Instale y ejecute [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. Seleccione `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, pulse <kbd>Espacio</kbd>, haga clic en **Install** y reinicie QuickLook.
3. En **RustyFiles**, active **Settings › DirectLook › Space opens QuickLook**.

---

## CLI y pruebas

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Licencia

[MIT](LICENSE)
