<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a> ·
  <a href="README.zh-TW.md">繁體中文</a> ·
  <a href="README.ja.md">日本語</a> ·
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.hi.md">हिंदी</a> ·
  <b>മലയാളം</b> ·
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
  <b>മൊബൈൽ, ഡെസ്ക്ടോപ്പ് ആപ്പ് പാക്കേജുകൾക്കായി തൽക്ഷണ <kbd>Space</kbd> പ്രിവ്യൂവും ഐക്കൺ തംബ്നെയിൽ പ്ലഗിനും.</b><br>
  <b>macOS</b>, <b>Windows</b> എന്നിവയ്‌ക്കായി ഒരൊറ്റ ശുദ്ധ Rust കോറിൽ നിർമ്മിച്ച നേറ്റീവ് Quick Look എക്സ്റ്റൻഷൻ.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows File Explorer എന്നിവയിൽ സുഗമമായി പ്രവർത്തിക്കുന്നു.
</p>

---

## പിന്തുണയ്ക്കുന്ന ഫോർമാറ്റുകൾ

| പ്ലാറ്റ്ഫോം | എക്സ്റ്റൻഷനുകൾ | വേർതിരിച്ചെടുക്കുന്ന വിവരങ്ങൾ |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | ആപ്പ് പേര്, പാക്കേജ് ID, പതിപ്പ്, min/target/compile SDK, ABI, അനുമതികൾ, ഫീച്ചറുകൾ, Launcher Activity, `debuggable` മുന്നറിയിപ്പ്, സിഗ്നേച്ചറുകൾ (`v1`/`v2`/`v3`/`v3.1`) &amp; X.509 സർട്ടിഫിക്കറ്റ് (SHA-256), AAB Protobuf മാനിഫെസ്റ്റ്, ഐക്കൺ |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | ആപ്പ് പേര്, Bundle ID, പതിപ്പ്, കുറഞ്ഞ OS, SDK, **iOS CgBI PNG സ്വയം ഡീകോഡിംഗ്**, `embedded.mobileprovision` (ടീം, UUID, കാലാവധി, ഉപകരണങ്ങൾ, സർട്ടിഫിക്കറ്റുകൾ), Entitlements, ATS, `iTunesMetadata.plist`, ഭാഷകൾ |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`), FA (`config.json`), ബണ്ടിൽ പേര്, പതിപ്പ്, API ലെവൽ, അനുമതികൾ, ABI, ഐക്കൺ |
| **Windows &amp; പാക്കേജുകൾ** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | പാക്കേജ് പേര്, പ്രസാധകൻ, പതിപ്പ്, ആർക്കിടെക്ചർ, OS പതിപ്പ്, ലോഗോ, വിവരണം |

---

## ബിൽഡും ഇൻസ്റ്റാളേഷനും

### macOS (RustyFiles macOS &amp; Finder)

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

**System Settings › General › Login Items &amp; Extensions › Quick Look** വഴി **AppLook Preview**, **AppLook Thumbnail** എന്നിവ പ്രവർത്തനക്ഷമമാക്കുക.

### Windows (RustyFiles Windows &amp; Explorer)

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

[QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) ഇൻസ്റ്റാൾ ചെയ്ത് `windows\dist\QuickLook.Plugin.AppLook.qlplugin` തിരഞ്ഞെടുത്ത് <kbd>Space</kbd> അമർത്തി **Install** ചെയ്യുക, തുടർന്ന് **RustyFiles**-ൽ **Settings › DirectLook › Space opens QuickLook** ഓൺ ചെയ്യുക.

## ലൈസൻസ്

[MIT](LICENSE)
