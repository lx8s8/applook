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
  <b>Мгновенный предпросмотр по <kbd>Пробелу</kbd> и миниатюры иконок для мобильных и десктопных пакетов приложений.</b><br>
  Единое ядро на чистом Rust для нативных расширений Quick Look на <b>macOS</b> и <b>Windows</b>.<br>
  Полная совместимость с <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder и Проводником Windows.
</p>

---

## Поддерживаемые форматы

| Платформа | Расширения | Извлекаемые данные |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | Название, ID пакета, версия/код, min/target/compile SDK, ABI, разрешения, функции, Launcher Activity и счётчики компонентов, флаг `debuggable`, схемы подписи (`v1`/`v2`/`v3`/`v3.1`) и сертификаты X.509 (SHA-256), AAB Protobuf манифест и динамические модули, split-APK, иконки |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | Название, Bundle ID, версия/сборка, минимальная ОС, SDK, устройства, тип расширения, **автоматическое декодирование iOS CgBI PNG**, `embedded.mobileprovision` (тип, команда, UUID, срок действия, устройства, сертификаты), Entitlements, ATS, `iTunesMetadata.plist`, заметки архива, языки |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) и FA (`config.json`), имя пакета, версия, уровень API, тип модуля, разрешения, ABI и иконка |
| **Windows и пакеты** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Имя, издатель, версия, архитектуры, версии ОС, возможности, логотип и описание |

---

## Сборка и установка

### macOS (RustyFiles macOS и Finder)

Требования: Rust (`cargo`), Xcode и `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

Включите **AppLook Preview** и **AppLook Thumbnail** в **Системные настройки › Основные › Объекты входа и расширения › Быстрый просмотр**.

### Windows (RustyFiles Windows и Проводник)

Требования: Rust (`cargo`) и .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. Установите и запустите [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. Выберите `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, нажмите <kbd>Пробел</kbd>, затем **Install** и перезапустите QuickLook.
3. В **RustyFiles** включите **Settings › DirectLook › Space opens QuickLook**.

---

## CLI и тесты

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Лицензия

[MIT](LICENSE)
