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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Vista previa instantánea con <kbd>Espacio</kbd> y miniaturas de iconos para paquetes móviles, de escritorio y juegos de consola.</b><br>
  Un único núcleo en Rust puro con <b>14 idiomas integrados</b> para <b>macOS</b>, <b>Windows</b> y <b>Linux</b>.<br>
  Compatible con <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Explorador de Windows y gestores de Linux (Nautilus / Dolphin / Thunar / Nemo).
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

## Formatos compatibles (30+)

| Plataforma | Extensiones | Información extraída |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nombre, ID, versión, SDKs, **desglose de tamaño**, pestañas ABI `.so` y **alineación 16 KB (Android 15+)**, **3.000+ reglas LibChecker offline**, componentes y `exported`, **permisos por nivel de riesgo**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons y `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nombre, Bundle ID, versión, **Mach-O checksec (arquitecturas, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG y `Assets.car` (BOM/LZFSE)**, perfiles, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Metadatos Stage/FA, **nombre real vía `resources.index` (RestoolV2)**, `.app`/`.hsp`, permisos, ELF `.so` e icono |
| **Linux / Tweak iOS** | `.deb` | Parser `ar`+`tar` (`gz`/`xz`/`zst`) en Rust puro, metadatos `control`, **detección de Tweaks Jailbreak (`MobileSubstrate` y Rootless `/var/jb`)** |
| **Windows / Paquetes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nombre, editor, versión, arquitecturas, OS objetivo, Capabilities, desglose y logotipo |
| **Juegos de consola** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), `.iso` de juegos (PS2/PS3/Xbox 360), carpetas extraídas (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Detección automática de `.pkg` (macOS vs PlayStation)** sin alterar las ISO de SO estándar, **diseño de 2 columnas + 5 pestañas (Info / Files / Images / Trophies / Details)**, trofeos e iconos PS4/PS5, Switch `.nsp`/`.xci` (con `prod.keys`), tarjeta PNG y renombrado en lote |

## Novedades en v0.4.0

- **Inspector de juegos de consola**: Soporte offline en Rust puro para PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS y Xbox 360 con portada ambiental, trofeos, galería y exportación de tarjeta.
- **Soporte completo de Linux**: Binario único `applook-linux` (sin dependencias GTK/WebKit) con generador de miniaturas (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) y ventana de vista previa local sin parpadeos.
- **Renombrado por lotes y reversión**: Plantillas personalizables (`{title} [{tid}] [v{version}]`) con historial JSON automático para deshacer.
- **Actualizador automático integrado (macOS y Windows)**: Comprobación de GitHub Releases con verificación `SHA256SUMS.txt` y actualización en un clic.
- **Mejoras visuales y Diff**: Cambio sin destellos blancos en macOS, corrección de esquinas redondeadas HiDPI en Windows y comparación Diff de dos paquetes. Consulta [CHANGELOG.md](CHANGELOG.md).

---

## Instalación en una línea

### macOS (RustyFiles y Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles y Explorador)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (sin root, `x86_64` y `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Compilar desde fuente: `bash scripts/install-linux.sh --from-source` · Desinstalar: `--uninstall`.

---

## CLI y pruebas

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Licencia

[MIT](LICENSE)
