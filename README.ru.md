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
  <a href="README.fr.md">Français</a> ·
  <a href="README.ar.md">العربية</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <b>Русский</b> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Мгновенный предпросмотр по <kbd>Пробелу</kbd> и миниатюры иконок для мобильных и десктопных пакетов.</b><br>
  Единое ядро на чистом Rust с <b>14 встроенными языками</b> для <b>macOS</b> и <b>Windows</b>.<br>
  Работает из коробки в <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder и Проводнике Windows.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Поддерживаемые форматы (21+)

| Платформа | Расширения | Извлекаемые данные |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Имя, ID пакета, версия, SDK, **визуальная разбивка размера**, вкладки ABI для `.so` и **выравнивание страниц 16 КБ (Android 15+)**, **3 000+ офлайн-правил LibChecker с подробными окнами**, компоненты и `exported`, **уровни риска разрешений и офлайн-поиск**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) с копированием SHA-256/SHA-1/MD5**, **композиция Adaptive Icon и растеризация `<vector>`**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Имя, Bundle ID, версия, разбивка размера, **статический аудит Mach-O (архитектуры, FairPlay, PIE, Swift/ObjC, dylib)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG и извлечение иконок из `Assets.car` (BOM/LZFSE)**, профили и сертификаты, **macOS XAR `.pkg` (`Distribution`/`PackageInfo`/аудит скриптов и подписи)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Метаданные Stage/FA, **реальное имя из бинарного `resources.index` (RestoolV2)**, пакеты `.app` и `.hsp`, разрешения, ELF `.so` и иконка |
| **Linux / iOS Tweak** | `.deb` | Чистый Rust парсер `ar` + `tar` (`gz`/`xz`/`zst`): метаданные `control`, зависимости, скрипты, **обнаружение iOS твиков (`MobileSubstrate` и Rootless `/var/jb`, `.dylib` и фильтры `.plist`)** |
| **Windows и пакеты** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Название, издатель, версия, архитектуры, возможности, разбивка размера и логотип |

## Новое в v0.3.0

- **Режим сравнения (Diff Mode)**: Перетащите два пакета в окно (или нажмите **Diff…** / `applook-cli --diff old new`), чтобы сравнить размер, смену подписи, разрешения, SDK, `.so` и `exported`-компоненты.
- **Быстрые действия**: Копирование SHA-256/SHA-1/MD5 в один клик; экспорт `.png`-иконки, отчёта `.md` или `.json`; кнопка **ADB Install** на macOS.
- **Миниатюры в Проводнике Windows / RustyFiles**: COM-расширение HKCU без прав администратора (`applook_thumb.dll`) со скруглёнными иконками и бейджами форматов.

---

## Установка одной командой

### macOS (RustyFiles и Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

Или скачайте **`AppLook-macOS-universal.dmg`** из [GitHub Releases](https://github.com/lx8s8/applook/releases) и запустите **`Install & Enable Quick Look.command`** (сборка из исходников: `./macos/scripts/build.sh --install`).

### Windows (RustyFiles и Проводник)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

Устанавливает `QuickLook.Plugin.AppLook.qlplugin` и регистрирует расширение миниатюр Windows (HKCU). В **RustyFiles** включите **Settings › DirectLook › Space opens QuickLook**.

---

## CLI и тесты

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Лицензия

[MIT](LICENSE)
