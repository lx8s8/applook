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

<div dir="rtl">

<p align="center">
  <b>معاينة فورية بالضغط على <kbd>Space</kbd> وصور مصغّرة لأيقونات حزم تطبيقات الهواتف وسطح المكتب.</b><br>
  نواة واحدة مكتوبة بالكامل بلغة Rust لتشغيل إضافات المعاينة السريعة على <b>macOS</b> و<b>Windows</b>.<br>
  مصممة للعمل بسلاسة مع <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a> وFinder وWindows Explorer.
</p>

---

## الصيغ المدعومة

| النظام | الامتدادات | البيانات المستخرجة |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | اسم التطبيق ومعرّف الحزمة، الإصدار، SDK الأدنى والمستهدف، معماريات ABI، الأذونات، الميزات، Launcher Activity وعدد المكوّنات، تحذير `debuggable`، مخططات التوقيع (`v1`/`v2`/`v3`/`v3.1`) وشهادات X.509 (SHA-256)، ملفات AAB Protobuf والوحدات الديناميكية والأيقونات |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | الاسم وBundle ID، الإصدار، أقل نظام تشغيل، SDK، الأجهزة المدعومة، **فك تشفير أيقونات iOS CgBI PNG تلقائياً**، `embedded.mobileprovision` (النوع، الفريق، UUID، تاريخ الانتهاء، الأجهزة، الشهادات)، Entitlements، ATS، `iTunesMetadata.plist`، ملاحظات الأرشيف واللغات |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) وFA (`config.json`)، اسم الحزمة، الإصدار، مستوى API، الأذونات والأيقونة |
| **Windows والحزم** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | الاسم، الناشر، الإصدار، المعماريات، إصدار النظام، الصلاحيات، الشعار والوصف |

---

## البناء والتثبيت

### macOS (متوافق مع RustyFiles macOS وFinder)

المتطلبات: Rust (`cargo`) وXcode و`xcodegen` (`brew install xcodegen`).

</div>

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

<div dir="rtl">

ثم فعّل **AppLook Preview** و**AppLook Thumbnail** من **إعدادات النظام › عام › عناصر تسجيل الدخول والملحقات › المعاينة السريعة (Quick Look)**.

### Windows (متوافق مع RustyFiles Windows وExplorer)

المتطلبات: Rust (`cargo`) و.NET SDK (8.0+).

</div>

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

<div dir="rtl">

1. ثبّت وشغّل [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. حدّد الملف `windows\dist\QuickLook.Plugin.AppLook.qlplugin` واضغط <kbd>Space</kbd> ثم اختر **Install** وأعد تشغيل QuickLook.
3. في **RustyFiles** فعّل خيار **Settings › DirectLook › Space opens QuickLook**.

## الترخيص

[MIT](LICENSE)

</div>
