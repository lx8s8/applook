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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>മൊബൈൽ, ഡെസ്ക്ടോപ്പ്, കൺസോൾ ഗെയിം പാക്കേജുകൾക്കായി തൽക്ഷണ <kbd>Space</kbd> പ്രിവ്യൂവും ഐക്കൺ തംബ്നെയിലുകളും.</b><br>
  <b>14 ഭാഷകളോടെ</b> <b>macOS</b>, <b>Windows</b>, <b>Linux</b> എന്നിവയെല്ലാം പിന്തുണയ്ക്കുന്ന ഒരൊറ്റ പ്യുവർ Rust എഞ്ചിൻ.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows Explorer, Linux ഫയൽ മാനേജറുകൾ (Nautilus / Dolphin / Thunar / Nemo) എന്നിവയിൽ നേരിട്ട് പ്രവർത്തിക്കുന്നു.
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

## പിന്തുണയ്ക്കുന്ന ഫോർമാറ്റുകൾ (30+)

| പ്ലാറ്റ്‌ഫോം | എക്സ്റ്റൻഷനുകൾ | വിശദാംശങ്ങൾ |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | ആപ്പ് പേര്, പാക്കേജ് ID, പതിപ്പ്, SDK, **വലിപ്പ വിഭജനം**, ABI ടാബ് `.so` &amp; **Android 15+ 16KB അലൈൻമെന്റ്**, **3,000+ ഓഫ്‌ലൈൻ LibChecker നിയമങ്ങൾ**, അനുമതികൾ, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons &amp; `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | പേര്, Bundle ID, **Mach-O സുരക്ഷാ പരിശോധന (FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`, **`PrivacyInfo.xcprivacy`**, **CgBI PNG &amp; `Assets.car`**, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA മെറ്റാഡാറ്റ, **`resources.index` (RestoolV2) വഴി യഥാർത്ഥ ആപ്പ് പേര്**, `.app`/`.hsp`, അനുമതികൾ, ELF `.so`, ഐക്കൺ |
| **Linux / iOS Tweak** | `.deb` | പ്യുവർ Rust `ar`+`tar` (`gz`/`xz`/`zst`) പാർസർ, `control`, **iOS Jailbreak Tweak കണ്ടെത്തൽ (`MobileSubstrate` &amp; Rootless `/var/jb`)** |
| **Windows / പാക്കേജുകൾ** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | പേര്, പ്രസാധകൻ, പതിപ്പ്, ആർക്കിടെക്ചർ, Capabilities, വലിപ്പ വിഭജനം, ലോഗോ |
| **കൺസോൾ ഗെയിമുകൾ** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), ഗെയിം `.iso` (PS2/PS3/Xbox 360), ഫോൾഡറുകൾ (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **macOS / PlayStation `.pkg` യാന്ത്രിക വേർതിരിവ്** (സാധാരണ OS ISO ബാധിക്കില്ല), **2-കോളം കവർ + 5 ടാബുകൾ (Info / Files / Images / Trophies / Details)**, PS4/PS5 ട്രോഫികളും ഐക്കണുകളും, Switch `prod.keys`, ഷെയർ കാർഡ് PNG &amp; ബാച്ച് റീനെയിം |

## v0.4.0 പ്രധാന സവിശേഷതകൾ

- **കൺസോൾ ഗെയിം ഇൻസ്പെക്ടർ**: PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS, Xbox 360 എന്നിവയ്ക്ക് സമ്പൂർണ ഓഫ്‌ലൈൻ വിശകലനം.
- **പൂർണ Linux പിന്തുണ (GTK/WebKit ആശ്രിതത്വമില്ലാതെ)**: ഒരൊറ്റ `applook-linux` ബൈനറി വഴി freedesktop തംബ്നെയിലുകളും (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) ഫ്ലിക്കർ-രഹിത പ്രിവ്യൂ വർക്ക്ബെഞ്ചും.
- **ബാച്ച് റീനെയിം &amp; റോൾബാക്ക് ലോഗ്**: ടെംപ്ലേറ്റ് പിന്തുണയും (`{title} [{tid}] [v{version}]`) JSON തിരിച്ചെടുക്കൽ ചരിത്രവും.
- **ബിൽറ്റ്-ഇൻ ഓട്ടോ-അപ്ഡേറ്റർ (macOS &amp; Windows)**: GitHub Releases പരിശോധന, `SHA256SUMS.txt` പരിശോധന, ഒറ്റ-ക്ലിക്ക് അപ്ഡേറ്റ്.
- **ദൃശ്യ മെച്ചപ്പെടുത്തലുകളും Diff മോഡും**: macOS വൈറ്റ്-ഫ്ലാഷ് ഒഴിവാക്കി, Windows HiDPI കോണുകൾ ശരിയാക്കി. വിശദാംശങ്ങൾ: [CHANGELOG.md](CHANGELOG.md).

---

## ഒറ്റ-വരി ഇൻസ്റ്റാളേഷൻ

### macOS (RustyFiles &amp; Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles &amp; Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (root ആവശ്യമില്ല, `x86_64` &amp; `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

സോഴ്സിൽ നിന്ന് ബിൽഡ്: `bash scripts/install-linux.sh --from-source` · അൺഇൻസ്റ്റാൾ: `--uninstall`.

---

## CLI &amp; ടെസ്റ്റുകൾ

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## ലൈസൻസ്

[MIT](LICENSE)
