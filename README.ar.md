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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center" dir="rtl">
  <b>معاينة فورية عبر زر <kbd>المسافة</kbd> وصور مصغرة لأيقونات حزم التطبيقات على الهاتف وسطح المكتب.</b><br>
  نواة Rust خالصة تدعم <b>14 لغة واجهة مدمجة</b> لنظامي <b>macOS</b> و<b>Windows</b>.<br>
  تعمل بسلاسة مع <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a> وFinder على macOS ومستكشف Windows.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## الصيغ المدعومة (21+)

| المنصة | الامتدادات | التفاصيل المستخرجة |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | الاسم، معرّف الحزمة، الإصدار، SDK، **شريط توزيع الحجم**، تبويبات ABI لمكتبات `.so` وفحص **محاذاة 16KB (Android 15+)**، **أكثر من 3,000 قاعدة LibChecker دون إنترنت مع نوافذ تفاصيل**، المكونات و`exported`، **تصنيف مخاطر الأذونات والبحث الفوري**، **شهادات APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) مع نسخ SHA-256/SHA-1/MD5**، **تركيب Adaptive Icon وتحويل `<vector>`**، ومحتويات AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | الاسم، Bundle ID، الإصدار، توزيع الحجم، **فحص Mach-O (المعماريات، FairPlay، PIE، Swift/ObjC)**، `Frameworks`/`PlugIns`/`Watch`، **تدقيق `PrivacyInfo.xcprivacy` (iOS 17+)**، **فك تشفير CgBI PNG واستخراج أيقونات `Assets.car` (BOM/LZFSE)**، ملفات التوفير والشهادات، وحزم **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | بيانات Stage/FA، **الاسم الحقيقي من `resources.index` الثنائي (RestoolV2)**، حزم `.app` و`.hsp`، الأذونات ومكتبات ELF `.so` |
| **Linux / iOS Tweak** | `.deb` | محلل Rust خالص لـ `ar` + `tar` (`gz`/`xz`/`zst`): بيانات `control`، الاعتماديات، **اكتشاف تعديلات iOS (`MobileSubstrate` وRootless `/var/jb`)** |
| **Windows والحزم** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | الاسم، الناشر، الإصدار، المعماريات، القدرات، توزيع الحجم والأيقونة |

## أبرز ميزات v0.3.0

- **وضع مقارنة حزمتين (Diff Mode)**: اسحب ملفين معاً (أو استخدم **Diff…** / `applook-cli --diff old new`) لمقارنة الحجم وتغير الشهادات والأذونات ومكتبات `.so` وSDKs.
- **إجراءات سريعة**: نسخ بصمات SHA-256/SHA-1/MD5 بنقرة واحدة؛ تصدير أيقونة `.png` أو تقرير `.md` أو `.json`؛ وتثبيت مباشر عبر **ADB Install** على macOS.
- **مصغرات Windows Explorer / RustyFiles**: امتداد COM على مستوى المستخدم HKCU (`applook_thumb.dll`) دون صلاحيات مسؤول.

---

## التثبيت بسطر واحد

### macOS (RustyFiles وFinder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

أو حمّل **`AppLook-macOS-universal.dmg`** من [GitHub Releases](https://github.com/lx8s8/applook/releases) وانقر نقراً مزدوجاً على **`Install & Enable Quick Look.command`**.

### Windows (RustyFiles ومستكشف الملفات)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

---

## سطر الأوامر والاختبارات

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## الرخصة

[MIT](LICENSE)
