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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>मोबाइल, डेस्कटॉप और कंसोल गेम पैकेजों के लिए तुरंत <kbd>Space</kbd> प्रीव्यू और आइकन थंबनेल।</b><br>
  <b>14 भाषाओं</b> के साथ एक शुद्ध Rust इंजन, जो <b>macOS</b>, <b>Windows</b> और <b>Linux</b> तीनों को सपोर्ट करता है।<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows Explorer और Linux फ़ाइल मैनेजर (Nautilus / Dolphin / Thunar / Nemo) के साथ सहज काम करता है।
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

## समर्थित फॉर्मेट (30+)

| प्लेटफॉर्म | एक्सटेंशन | निकाला गया विवरण |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | ऐप नाम, पैकेज ID, संस्करण, SDK, **आकार विभाजन**, ABI टैब `.so` व **Android 15+ 16KB अलाइनमेंट**, **3,000+ ऑफ़लाइन LibChecker नियम**, कॉम्पोनेंट व `exported`, **जोखिम-स्तरीय अनुमतियाँ**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons व `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | नाम, Bundle ID, **Mach-O सुरक्षा जाँच (FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG व `Assets.car`**, प्रोफ़ाइल, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA मेटाडेटा, **`resources.index` (RestoolV2) से वास्तविक ऐप नाम**, `.app`/`.hsp`, अनुमतियाँ, ELF `.so` व आइकन |
| **Linux / iOS Tweak** | `.deb` | शुद्ध Rust `ar`+`tar` (`gz`/`xz`/`zst`) पार्सर, `control`, **iOS Jailbreak Tweak पहचान (`MobileSubstrate` व Rootless `/var/jb`)** |
| **Windows / पैकेज** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | नाम, प्रकाशक, संस्करण, आर्किटेक्चर, लक्ष्य OS, Capabilities और लोगो |
| **कंसोल गेम** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), गेम `.iso` (PS2/PS3/Xbox 360), एक्सट्रैक्टेड फ़ोल्डर (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **`.pkg` और `.iso` की मैजिक-बाइट पहचान** (सामान्य OS ISO प्रभावित नहीं), **दो-कॉलम कवर + 5 टैब (Info / Files / Images / Trophies / Details)**, PS4/PS5 ट्रॉफी डिक्रिप्शन (ESFM), Switch `prod.keys`, 1200×630 शेयर कार्ड और बैच रीनेम |

## v0.4.0 मुख्य विशेषताएँ

- **कंसोल गेम इंस्पेक्टर**: PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS और Xbox 360 के लिए पूर्ण ऑफ़लाइन विश्लेषण।
- **पूर्ण Linux सपोर्ट (बिना GTK/WebKit)**: एकल Rust बाइनरी `applook-linux` जो freedesktop थंबनेलर (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) और फ़्लिकर-मुक्त लोकल प्रीव्यू वर्कबेंच प्रदान करता है।
- **बैच रीनेम और रोलबैक लॉग**: कस्टम टेम्पलेट (`{title} [{tid}] [v{version}]`) और स्वचालित JSONL रीवर्ट लॉग।
- **बिल्ट-इन ऑटो-अपडेटर (macOS व Windows)**: GitHub Releases जाँच, `SHA256SUMS.txt` सत्यापन और एक-क्लिक अपडेट।
- **दृश्य सुधार और Diff**: macOS में व्हाइट-फ़्लैश रहित स्विचिंग, Windows HiDPI गोलाकार कोने ठीक और 2-पैकेज Diff। विवरण: [CHANGELOG.md](CHANGELOG.md)।

---

## एक-पंक्ति इंस्टॉलेशन

### macOS (RustyFiles व Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles व Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (बिना root, `x86_64` व `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

सोर्स से बिल्ड: `bash scripts/install-linux.sh --from-source` · अनइंस्टॉल: `--uninstall`।

---

## CLI और टेस्ट

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## लाइसेंस

[MIT](LICENSE)
