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
  <b>മൊബൈൽ, ഡെസ്‌ക്‌ടോപ്പ് ആപ്പ് പാക്കേജുകൾക്കായുള്ള തൽക്ഷണ <kbd>Space</kbd> പ്രിവ്യൂവും ഐക്കൺ തംബ്നെയിലുകളും.</b><br>
  <b>14 ഭാഷകളുള്ള</b> പ്യുവർ Rust കോർ — <b>macOS</b>-ലും <b>Windows</b>-ലും പ്രവർത്തിക്കുന്നു.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows File Explorer എന്നിവയുമായി പൂർണ്ണമായും പൊരുത്തപ്പെടുന്നു.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## പിന്തുണയ്ക്കുന്ന ഫോർമാറ്റുകൾ (21+)

| പ്ലാറ്റ്‌ഫോം | എക്സ്റ്റൻഷനുകൾ | വേർതിരിച്ചെടുക്കുന്ന വിവരങ്ങൾ |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | ആപ്പ് പേര്, പാക്കേജ് ID, പതിപ്പ്, SDK, **സൈസ് ബ്രേക്ക്ഡൗൺ ബാർ**, ABI ടാബ് `.so` + **Android 15+ 16KB അലൈൻമെന്റ്**, **3,000+ ഓഫ്‌ലൈൻ LibChecker നിയമങ്ങൾ**, ഘടകങ്ങൾ &amp; `exported`, **റിസ്ക്-അധിഷ്ഠിത അനുമതികളും തിരയലും**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) SHA-256/SHA-1/MD5 കോപ്പി**, **Adaptive Icon &amp; `<vector>` റെൻഡറിംഗ്**, AAR വിശകലനം |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | പേര്, Bundle ID, പതിപ്പ്, സൈസ് ബ്രേക്ക്ഡൗൺ, **Mach-O ഓഡിറ്റ് (FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG &amp; `Assets.car` (BOM/LZFSE) ഐക്കൺ**, പ്രൊവിഷനിംഗ്, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA മെറ്റാഡാറ്റ, **ബൈനറി `resources.index` (RestoolV2) വഴി യഥാർത്ഥ ആപ്പ് പേര്**, `.app` &amp; `.hsp` പാക്കേജുകൾ, ELF `.so` |
| **Linux / iOS Tweak** | `.deb` | പ്യുവർ Rust `ar` + `tar` (`gz`/`xz`/`zst`): `control` മെറ്റാഡാറ്റ, **iOS Tweak കണ്ടെത്തൽ (`MobileSubstrate` &amp; Rootless `/var/jb`)** |
| **Windows &amp; പാക്കേജുകൾ** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | പേര്, പ്രസാധകൻ, പതിപ്പ്, ആർക്കിടെക്ചർ, സൈസ് ബ്രേക്ക്ഡൗൺ, ലോഗോ |

## v0.3.0 സവിശേഷതകൾ

- **രണ്ട് പാക്കേജ് Diff മോഡ്**: രണ്ട് ഫയലുകൾ ഡ്രോപ്പ് ചെയ്യുക (അല്ലെങ്കിൽ **Diff…** / `applook-cli --diff old new`) — വലുപ്പം, സിഗ്നേച്ചർ മാറ്റം, അനുമതികൾ, SDK, `.so` മാറ്റങ്ങൾ എന്നിവ താരതമ്യം ചെയ്യുക.
- **വേഗത്തിലുള്ള പ്രവർത്തനങ്ങൾ**: SHA-256/SHA-1/MD5 ഒറ്റ-ക്ലിക്ക് കോപ്പി; `.png` ഐക്കൺ, `.md` റിപ്പോർട്ട്, `.json` എക്സ്പോർട്ട്; macOS-ൽ **ADB Install**.
- **Windows Explorer / RustyFiles തംബ്നെയിലുകൾ**: അഡ്മിൻ ആവശ്യമില്ലാത്ത HKCU COM എക്സ്റ്റൻഷൻ (`applook_thumb.dll`).

---

## ഒറ്റ-വരി ഇൻസ്റ്റാളേഷൻ

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

അല്ലെങ്കിൽ [GitHub Releases](https://github.com/lx8s8/applook/releases)-ൽ നിന്ന് **`AppLook-macOS-universal.dmg`** ഡൗൺലോഡ് ചെയ്ത് **`Install & Enable Quick Look.command`** തുറക്കുക.

### Windows (RustyFiles &amp; Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

---

## CLI &amp; ടെസ്റ്റുകൾ

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## ലൈസൻസ്

[MIT](LICENSE)
