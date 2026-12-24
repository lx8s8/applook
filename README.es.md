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
  <b>Vista rápida con <kbd>Espacio</kbd> y miniaturas de iconos para paquetes móviles y de escritorio.</b><br>
  Un único núcleo en Rust puro con <b>14 idiomas integrados</b> para <b>macOS</b> y <b>Windows</b>.<br>
  Funciona de serie con <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder y el Explorador de Windows.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Formatos compatibles (21+)

| Plataforma | Extensiones | Detalles extraídos |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nombre, ID de paquete, versión, SDK, **desglose visual de tamaño**, pestañas por ABI para `.so` con **alineación de página de 16 KB (Android 15+)**, **3.000+ reglas offline de LibChecker con modales clicables**, componentes y `exported`, **permisos por nivel de riesgo y búsqueda offline**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) con copia rápida de SHA-256/SHA-1/MD5**, **Adaptive Icons y rasterización de `<vector>`**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nombre, Bundle ID, versión, desglose de tamaño, **análisis estático Mach-O (arquitecturas, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **decodificación CgBI PNG y extracción de iconos en `Assets.car` (BOM/LZFSE)**, perfiles de aprovisionamiento, **`.pkg` XAR de macOS (`Distribution`/`PackageInfo`/auditoría de scripts y certificados)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Metadatos Stage/FA, **nombre real desde `resources.index` binario (RestoolV2)**, paquetes `.app` y `.hsp`, permisos, ELF `.so` e icono |
| **Linux / iOS Tweak** | `.deb` | Parser puro en Rust `ar` + `tar` (`gz`/`xz`/`zst`): metadatos `control`, dependencias, alerta de scripts, **detección de tweaks de iOS (`MobileSubstrate` y Rootless `/var/jb`, `.dylib` y filtros `.plist`)** |
| **Windows y Paquetes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nombre, editor, versión, arquitecturas, capacidades, desglose de tamaño y logotipo |

## Novedades en v0.3.0

- **Modo Diff entre dos paquetes**: Arrastra dos archivos a la ventana (o usa **Diff…** / `applook-cli --diff old new`) para comparar tamaño, cambios de firma, permisos, SDKs, `.so` y componentes `exported`.
- **Acciones rápidas**: Copia con un clic de huellas SHA-256/SHA-1/MD5; exportación de icono `.png`, informe `.md` o `.json`; botón **ADB Install** en macOS.
- **Miniaturas en Windows Explorer / RustyFiles**: Extensión COM HKCU sin administrador (`applook_thumb.dll`) con iconos redondeados e insignia de formato.

---

## Instalación en una línea

### macOS (RustyFiles y Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

O descarga **`AppLook-macOS-universal.dmg`** desde [GitHub Releases](https://github.com/lx8s8/applook/releases) y haz doble clic en **`Install & Enable Quick Look.command`** (compilación local: `./macos/scripts/build.sh --install`).

### Windows (RustyFiles y Explorador)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

Instala `QuickLook.Plugin.AppLook.qlplugin` y registra automáticamente la extensión de miniaturas de Windows (HKCU). En **RustyFiles**, activa **Settings › DirectLook › Space opens QuickLook**.

---

## CLI y pruebas

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Licencia

[MIT](LICENSE)
