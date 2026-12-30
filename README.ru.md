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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Мгновенный просмотр по <kbd>Пробелу</kbd> и миниатюры иконок для мобильных, десктопных и консольных игровых пакетов.</b><br>
  Единое ядро на чистом Rust с <b>14 языками интерфейса</b> для <b>macOS</b>, <b>Windows</b> и <b>Linux</b>.<br>
  Бесшовно работает с <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Проводником Windows и файловыми менеджерами Linux (Nautilus / Dolphin / Thunar / Nemo).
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

## Поддерживаемые форматы (30+)

| Платформа | Расширения | Извлекаемые данные |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Имя, ID пакета, версия, SDK, **разбивка размера**, вкладки ABI `.so` и **выравнивание 16 КБ (Android 15+)**, **3 000+ оффлайн-правил LibChecker**, компоненты и `exported`, **уровни риска разрешений**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons и `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Имя, Bundle ID, версия, **Mach-O checksec (архитектуры, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG и `Assets.car` (BOM/LZFSE)**, профили, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Метаданные Stage/FA, **реальное имя из `resources.index` (RestoolV2)**, `.app`/`.hsp`, разрешения, ELF `.so` и иконка |
| **Linux / iOS Tweak** | `.deb` | Парсер `ar`+`tar` (`gz`/`xz`/`zst`) на чистом Rust, `control`, **обнаружение Jailbreak-твиков (`MobileSubstrate` и Rootless `/var/jb`)** |
| **Windows / Пакеты** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Имя, издатель, версия, архитектуры, целевая ОС, Capabilities, разбивка и логотип |
| **Консольные игры** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), игровые `.iso` (PS2/PS3/Xbox 360), распакованные папки (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Распознавание `.pkg` и `.iso` по magic-байтам** (обычные ISO ОС не затрагиваются), **двухколоночный вид + 5 вкладок (Info / Files / Images / Trophies / Details)**, расшифровка трофеев PS4/PS5 (ESFM), Switch `.nsp`/`.xci` (`prod.keys`), карточка PNG 1200×630 и пакетное переименование |

## Главное в v0.4.0

- **Инспектор консольных игр**: Полный оффлайн-анализ PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS и Xbox 360 с обложкой, трофеями, галереей и экспортом карточки.
- **Полная поддержка Linux (без GTK/WebKit)**: Единый бинарник `applook-linux` с freedesktop-генератором миниатюр (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) и локальной панелью просмотра без мерцания.
- **Пакетное переименование и откат**: Шаблоны (`{title} [{tid}] [v{version}]`) с автоматическим журналом отката JSONL.
- **Встроенное автообновление (macOS и Windows)**: Проверка GitHub Releases с верификацией `SHA256SUMS.txt` и установкой в один клик.
- **Визуальная полировка и Diff**: Устранены белые вспышки в macOS, исправлены скругления HiDPI в Windows, добавлен режим Diff. Подробнее см. [CHANGELOG.md](CHANGELOG.md).

---

## Установка одной командой

### macOS (RustyFiles и Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles и Проводник)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (без root, `x86_64` и `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Сборка из исходников: `bash scripts/install-linux.sh --from-source` · Удаление: `--uninstall`.

---

## CLI и тесты

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Лицензия

[MIT](LICENSE)
