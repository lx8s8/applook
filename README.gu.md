<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <a href="README.ml.md">മലയാളം</a> ·
  <b>ગુજરાતી</b> ·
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
  <b>મોબાઇલ અને ડેસ્કટોપ એપ્લિકેશન પેકેજો માટે ત્વરિત <kbd>Space</kbd> પૂર્વાવલોકન અને આઇકન થંબનેલ્સ.</b><br>
  <b>14 બિલ્ટ-ઇન ભાષાઓ</b> સાથે શુદ્ધ Rust કોર — <b>macOS</b> અને <b>Windows</b> બંને માટે.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder અને Windows File Explorer સાથે સરળતાથી કામ કરે છે.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## સમર્થિત ફોર્મેટ્સ (21+)

| પ્લેટફોર્મ | એક્સ્ટેન્શન્સ | કાઢેલી વિગતો |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | એપ નામ, પેકેજ ID, વર્ઝન, SDK, **સાઇઝ બ્રેકડાઉન બાર**, ABI ટેબ `.so` + **Android 15+ 16KB અલાઇનમેન્ટ**, **3,000+ ઓફલાઇન LibChecker નિયમો**, ઘટકો &amp; `exported`, **જોખમ-સ્તરીય પરવાનગીઓ અને લાઇવ શોધ**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) SHA-256/SHA-1/MD5 કોપી**, **Adaptive Icon અને `<vector>` રેન્ડરિંગ**, AAR વિશ્લેષણ |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | એપ નામ, Bundle ID, વર્ઝન, સાઇઝ બ્રેકડાઉન, **Mach-O ઓડિટ (FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG &amp; `Assets.car` (BOM/LZFSE) આઇકન**, પ્રોવિઝનિંગ, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA મેટાડેટા, **બાઇનરી `resources.index` (RestoolV2) દ્વારા વાસ્તવિક એપ નામ**, `.app` અને `.hsp` પેકેજો, ELF `.so` |
| **Linux / iOS Tweak** | `.deb` | શુદ્ધ Rust `ar` + `tar` (`gz`/`xz`/`zst`): `control` મેટાડેટા, **iOS Tweak ઓળખ (`MobileSubstrate` અને Rootless `/var/jb`)** |
| **Windows અને પેકેજો** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | નામ, પ્રકાશક, વર્ઝન, આર્કિટેક્ચર, સાઇઝ બ્રેકડાઉન અને લોગો |

## v0.3.0 મુખ્ય વિશેષતાઓ

- **બે પેકેજ Diff મોડ**: બે ફાઇલો વિંડોમાં ડ્રોપ કરો (અથવા **Diff…** / `applook-cli --diff old new`) અને કદ તફાવત, સહી ફેરફાર, પરવાનગીઓ, SDK અને `.so` ફેરફારો તપાસો.
- **ઝડપી ક્રિયાઓ**: SHA-256/SHA-1/MD5 એક-ક્લિક કોપી; `.png` આઇકન, `.md` રિપોર્ટ અને `.json` નિકાસ; macOS માં **ADB Install**.
- **Windows Explorer / RustyFiles થંબનેલ્સ**: એડમિન વગર HKCU COM એક્સ્ટેંશન (`applook_thumb.dll`).

---

## એક-લાઇન ઇન્સ્ટોલેશન

### macOS (RustyFiles અને Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

અથવા [GitHub Releases](https://github.com/lx8s8/applook/releases) માંથી **`AppLook-macOS-universal.dmg`** ડાઉનલોડ કરી **`Install & Enable Quick Look.command`** ચલાવો.

### Windows (RustyFiles અને Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

---

## CLI અને ટેસ્ટ્સ

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## લાઇસન્સ

[MIT](LICENSE)
