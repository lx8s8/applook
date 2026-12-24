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
  <b>મોબાઇલ અને ડેસ્કટોપ એપ પેકેજો માટે ત્વરિત <kbd>Space</kbd> પ્રિવ્યુ અને આઇકન થંબનેલ પ્લગઇન.</b><br>
  <b>macOS</b> અને <b>Windows</b> માટે એક જ શુદ્ધ Rust કોર પર આધારિત નેટિવ Quick Look એક્સ્ટેંશન.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder અને Windows File Explorer સાથે સરળતાથી કામ કરે છે.
</p>

---

## સમર્થિત ફોર્મેટ્સ

| પ્લેટફોર્મ | એક્સ્ટેંશન | પ્રાપ્ત થતી માહિતી |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | એપનું નામ, પેકેજ ID, વર્ઝન, min/target/compile SDK, ABI, પરવાનગીઓ, ફીચર્સ, Launcher Activity, `debuggable` ચેતવણી, સિગ્નેચર (`v1`/`v2`/`v3`/`v3.1`) અને X.509 સર્ટિફિકેટ (SHA-256), AAB Protobuf મેનિફેસ્ટ, આઇકન |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | એપનું નામ, Bundle ID, વર્ઝન, ન્યૂનતમ OS, SDK, **ઓટોમેટિક iOS CgBI PNG ડિકોડિંગ**, `embedded.mobileprovision` (પ્રોફાઇલ પ્રકાર, ટીમ, UUID, સમાપ્તિ સ્થિતિ, ઉપકરણો, સર્ટિફિકેટ્સ), Entitlements, ATS, `iTunesMetadata.plist`, ભાષાઓ |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) અને FA (`config.json`), બંડલ નામ, વર્ઝન, API લેવલ, પરવાનગીઓ, ABI અને આઇકન |
| **Windows અને પેકેજો** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | પેકેજ નામ, પ્રકાશક, વર્ઝન, આર્કિટેક્ચર, OS વર્ઝન, લોગો અને વર્ણન |

---

## બિલ્ડ અને ઇન્સ્ટોલેશન

### macOS (RustyFiles macOS અને Finder)

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

**System Settings › General › Login Items &amp; Extensions › Quick Look** માં **AppLook Preview** અને **AppLook Thumbnail** ચાલુ કરો.

### Windows (RustyFiles Windows અને Explorer)

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

[QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) ઇન્સ્ટોલ કરીને `windows\dist\QuickLook.Plugin.AppLook.qlplugin` પસંદ કરો, <kbd>Space</kbd> દબાવી **Install** કરો અને **RustyFiles** માં **Settings › DirectLook › Space opens QuickLook** ચાલુ કરો.

## લાઇસન્સ

[MIT](LICENSE)
