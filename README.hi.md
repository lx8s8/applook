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
  <b>मोबाइल और डेस्कटॉप ऐप पैकेज के लिए त्वरित <kbd>Space</kbd> पूर्वावलोकन और आइकन थंबनेल।</b><br>
  <b>14 अंतर्निहित भाषाओं</b> के साथ एक शुद्ध Rust कोर — <b>macOS</b> और <b>Windows</b> दोनों के लिए।<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder और Windows File Explorer के साथ सीधे काम करता है।
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## समर्थित प्रारूप (21+)

| प्लेटफ़ॉर्म | एक्सटेंशन | निकाली गई जानकारी |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | ऐप नाम, पैकेज ID, संस्करण, SDK, **आकार विभाजन बार**, ABI टैब `.so` + **Android 15+ 16KB पेज एलाइनमेंट**, **3,000+ ऑफ़लाइन LibChecker नियम (क्लिक विवरण सहित)**, घटक व `exported`, **जोखिम-स्तरीय अनुमतियाँ व लाइव खोज**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) SHA-256/SHA-1/MD5 कॉपी**, **Adaptive Icon व `<vector>` रेंडरिंग**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | ऐप नाम, Bundle ID, संस्करण, आकार विभाजन, **Mach-O सुरक्षा जाँच (आर्किटेक्चर, FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG और `Assets.car` (BOM/LZFSE) आइकन**, प्रोविज़निंग व प्रमाणपत्र, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA मेटाडेटा, **बाइनरी `resources.index` (RestoolV2) से वास्तविक ऐप नाम**, `.app` व `.hsp` पैकेज, अनुमतियाँ, ELF `.so` |
| **Linux / iOS Tweak** | `.deb` | शुद्ध Rust `ar` + `tar` (`gz`/`xz`/`zst`): `control` मेटाडेटा, निर्भरताएँ, **iOS जेलब्रेक Tweak पहचान (`MobileSubstrate` व Rootless `/var/jb`)** |
| **Windows व पैकेज** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | नाम, प्रकाशक, संस्करण, आर्किटेक्चर, क्षमताएँ, आकार विभाजन व लोगो |

## v0.3.0 की प्रमुख विशेषताएँ

- **टू-पैकेज Diff मोड**: दो फ़ाइलें विंडो में ड्रॉप करें (या **Diff…** / `applook-cli --diff old new`) और आकार अंतर, हस्ताक्षर परिवर्तन, अनुमतियाँ, SDK व `.so` बदलाव देखें।
- **त्वरित क्रियाएँ**: SHA-256/SHA-1/MD5 एक-क्लिक कॉपी; `.png` आइकन, `.md` रिपोर्ट व `.json` निर्यात; macOS में एक-क्लिक **ADB Install**।
- **Windows Explorer / RustyFiles थंबनेल**: बिना एडमिन HKCU COM एक्सटेंशन (`applook_thumb.dll`) — फ़ॉर्मेट बैज सहित गोलाकार ऐप आइकन।

---

## एक-पंक्ति स्थापना

### macOS (RustyFiles व Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

या [GitHub Releases](https://github.com/lx8s8/applook/releases) से **`AppLook-macOS-universal.dmg`** डाउनलोड कर **`Install & Enable Quick Look.command`** चलाएँ।

### Windows (RustyFiles व Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

---

## CLI व परीक्षण

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## लाइसेंस

[MIT](LICENSE)
