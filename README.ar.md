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
  <b>العربية</b> ·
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
  <b>معاينة فورية بزر <kbd>المسافة</kbd> وصور مصغّرة للأيقونات لحزم تطبيقات الهواتف وسطح المكتب وألعاب الأجهزة المنزلية.</b><br>
  نواة Rust خالصة تدعم <b>14 لغة واجهة</b> وتعمل على <b>macOS</b> و<b>Windows</b> و<b>Linux</b>.<br>
  متوافقة بالكامل مع <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a> وmacOS Finder ومستكشف Windows ومديري ملفات Linux (Nautilus / Dolphin / Thunar / Nemo).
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

## الصيغ المدعومة (+30)

| المنصة | الامتدادات | التفاصيل المستخرجة |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | الاسم ومعرّف الحزمة والإصدار وSDK وتوزيع الحجم ومكتبات `.so` ومحاذاة 16KB (Android 15+) و**+3,000 قاعدة LibChecker بدون اتصال** وتصنيف الأذونات و**شهادات APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)** وAdaptive Icons و`<vector>` وAAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | الاسم وBundle ID وفحص Mach-O الأمني (المعماريات وFairPlay وPIE وSwift/ObjC) و`Frameworks`/`PlugIns` و`PrivacyInfo.xcprivacy` وفك تشفير CgBI PNG و`Assets.car` وحزم macOS XAR `.pkg` |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | بيانات Stage/FA واستخراج الاسم الحقيقي عبر `resources.index` (RestoolV2) والأذونات ومكتبات ELF `.so` والأيقونات |
| **Linux / iOS Tweak** | `.deb` | محلّل `ar`+`tar` (`gz`/`xz`/`zst`) بلغة Rust خالصة، وبيانات `control`، وكشف أدوات Jailbreak (`MobileSubstrate` وRootless `/var/jb`) |
| **Windows / الحزم** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | الاسم والناشر والإصدار والمعماريات والقدرات وتوزيع الحجم والشعار |
| **ألعاب الأجهزة المنزلية** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), أقراص `.iso` للألعاب (PS2/PS3/Xbox 360), المجلدات المستخرجة (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **تمييز `.pkg` و`.iso` بالبايتات السحرية** (دون التأثير على أقراص أنظمة التشغيل العادية)، **تخطيط بعمودين و5 تبويبات (Info / Files / Images / Trophies / Details)**، فك تشفير جوائز PS4/PS5 (ESFM)، دعم Switch `prod.keys`، وتصدير بطاقة PNG 1200×630 وإعادة التسمية الدفعية |

## أبرز ميزات v0.4.0

- **فاحص حزم ألعاب الأجهزة المنزلية**: دعم كامل بدون اتصال لـ PS5/PS4/PS3/PS2 وSwitch وWii U NUS وXbox 360 مع الغلاف والجوائز ومعرض الصور.
- **دعم Linux الكامل (دون تبعيات GTK/WebKit)**: ملف تنفيذي واحد `applook-linux` يوفّر مصغّرات freedesktop (Nautilus وDolphin وThunar وNemo وRustyFiles) ونافذة معاينة محلية بدون وميض.
- **إعادة التسمية الدفعية وسجل التراجع**: قوالب مخصصة (`{title} [{tid}] [v{version}]`) مع سجلات تراجع JSONL تلقائية.
- **تحديث تلقائي مدمج (macOS وWindows)**: فحص GitHub Releases مع التحقق عبر `SHA256SUMS.txt` والتحديث بنقرة واحدة.
- **تحسينات بصرية ومقارنة Diff**: إزالة الوميض الأبيض على macOS وإصلاح الزوايا المستديرة على Windows HiDPI. طالع [CHANGELOG.md](CHANGELOG.md).

---

## التثبيت بأمر واحد

### macOS (RustyFiles وFinder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles ومستكشف الملفات)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (بدون صلاحيات root، `x86_64` و`arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

البناء من المصدر: `bash scripts/install-linux.sh --from-source` · الإزالة: `--uninstall`.

---

## سطر الأوامر والاختبارات

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## الرخصة

[MIT](LICENSE)
