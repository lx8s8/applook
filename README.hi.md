<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <b>हिंदी</b> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <a href="README.gu.md">ગુજરાતી</a> ·
  <a href="README.es.md">Español</a> ·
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
  <b>मोबाइल और डेस्कटॉप ऐप पैकेजों के लिए तुरंत <kbd>Space</kbd> प्रीव्यू और आइकन थंबनेल प्लगइन।</b><br>
  <b>macOS</b> और <b>Windows</b> के लिए एक ही शुद्ध Rust कोर पर आधारित नेटिव Quick Look एक्सटेंशन।<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder और Windows File Explorer के साथ सहजता से काम करता है।
</p>

---

## समर्थित फ़ॉर्मेट

| प्लेटफ़ॉर्म | एक्सटेंशन | निकाली गई जानकारी |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | ऐप नाम, पैकेज ID, वर्ज़न, min/target/compile SDK, ABI, अनुमतियाँ (Permissions), फीचर्स, Launcher Activity और कंपोनेंट संख्या, `debuggable` चेतावनी, सिग्नेचर (`v1`/`v2`/`v3`/`v3.1`) और X.509 सर्टिफिकेट (SHA-256), AAB Protobuf मैनिफ़ेस्ट व मॉड्यूल, आइकन |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | ऐप नाम, Bundle ID, वर्ज़न/बिल्ड, न्यूनतम OS, SDK, डिवाइस परिवार, **स्वचालित iOS CgBI PNG डिकोडिंग**, `embedded.mobileprovision` (प्रोफ़ाइल प्रकार, टीम, UUID, समाप्ति स्थिति, डिवाइस, डेवलपर सर्टिफिकेट), Entitlements, ATS, `iTunesMetadata.plist`, भाषाएँ |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) और FA (`config.json`), बंडल नाम, वर्ज़न, API स्तर, अनुमतियाँ, ABI और आइकन |
| **Windows व पैकेज** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | पैकेज नाम, प्रकाशक, वर्ज़न, आर्किटेक्चर, OS संस्करण, क्षमताएँ, लोगो और विवरण |

---

## बिल्ड और इंस्टॉलेशन

### macOS (RustyFiles macOS और Finder)

आवश्यकताएँ: Rust (`cargo`), Xcode और `xcodegen` (`brew install xcodegen`)।

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

**System Settings › General › Login Items &amp; Extensions › Quick Look** में **AppLook Preview** और **AppLook Thumbnail** को सक्षम करें।

### Windows (RustyFiles Windows और Explorer)

आवश्यकताएँ: Rust (`cargo`) और .NET SDK (8.0+)।

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) इंस्टॉल करें और चलाएँ।
2. `windows\dist\QuickLook.Plugin.AppLook.qlplugin` चुनें, <kbd>Space</kbd> दबाएँ, **Install** पर क्लिक करें और QuickLook पुनः आरंभ करें।
3. **RustyFiles** में **Settings › DirectLook › Space opens QuickLook** चालू करें।

---

## लाइसेंस

[MIT](LICENSE)
