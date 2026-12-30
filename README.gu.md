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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>મોબાઇલ, ડેસ્કટોપ અને કન્સોલ ગેમ પેકેજો માટે તરત <kbd>Space</kbd> પ્રિવ્યૂ અને આઇકન થંબનેલ્સ.</b><br>
  <b>14 ભાષાઓ</b> સાથે એક શુદ્ધ Rust એન્જિન, જે <b>macOS</b>, <b>Windows</b> અને <b>Linux</b> ત્રણેયને સપોર્ટ કરે છે.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows Explorer અને Linux ફાઇલ મેનેજર (Nautilus / Dolphin / Thunar / Nemo) સાથે સીધું કામ કરે છે.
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

## સમર્થિત ફોર્મેટ્સ (30+)

| પ્લેટફોર્મ | એક્સટેન્શન્સ | મેળવેલી વિગતો |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | એપ નામ, પેકેજ ID, આવૃત્તિ, SDK, **કદ વિભાજન**, ABI ટેબ `.so` અને **Android 15+ 16KB અલાઇનમેન્ટ**, **3,000+ ઓફલાઇન LibChecker નિયમો**, પરવાનગીઓ, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons અને `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | નામ, Bundle ID, **Mach-O સુરક્ષા તપાસ (FairPlay, PIE, Swift/ObjC)**, `Frameworks`/`PlugIns`, **`PrivacyInfo.xcprivacy`**, **CgBI PNG અને `Assets.car`**, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA મેટાડેટા, **`resources.index` (RestoolV2) દ્વારા વાસ્તવિક એપ નામ**, `.app`/`.hsp`, પરવાનગીઓ, ELF `.so`, આઇકન |
| **Linux / iOS Tweak** | `.deb` | શુદ્ધ Rust `ar`+`tar` (`gz`/`xz`/`zst`) પાર્સર, `control`, **iOS Jailbreak Tweak ઓળખ (`MobileSubstrate` અને Rootless `/var/jb`)** |
| **Windows / પેકેજો** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | નામ, પ્રકાશક, આવૃત્તિ, આર્કિટેક્ચર, Capabilities, કદ વિભાજન, લોગો |
| **કન્સોલ ગેમ્સ** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), ગેમ `.iso` (PS2/PS3/Xbox 360), ફોલ્ડર્સ (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **macOS અને PlayStation `.pkg` ની સ્વચાલિત ઓળખ** (સામાન્ય OS ISO અસરગ્રસ્ત નહીં), **2-કોલમ કવર + 5 ટેબ (Info / Files / Images / Trophies / Details)**, PS4/PS5 ટ્રોફી અને આઇકન્સ, Switch `prod.keys`, શેર કાર્ડ PNG અને બેચ રિનેમ |

## v0.4.0 મુખ્ય વિશેષતાઓ

- **કન્સોલ ગેમ ઇન્સ્પેક્ટર**: PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS અને Xbox 360 માટે સંપૂર્ણ ઓફલાઇન વિશ્લેષણ.
- **સંપૂર્ણ Linux સપોર્ટ (GTK/WebKit વગર)**: એક જ `applook-linux` બાઇનરી દ્વારા freedesktop થંબનેલર (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) અને ફ્લિકર-મુક્ત પ્રિવ્યૂ વર્કબેન્ચ.
- **બેચ રિનેમ અને રોલબેક લોગ**: કસ્ટમ ટેમ્પ્લેટ્સ (`{title} [{tid}] [v{version}]`) અને ઓટો JSON રિવર્ટ ઇતિહાસ.
- **બિલ્ટ-ઇન ઓટો-અપડેટર (macOS અને Windows)**: GitHub Releases તપાસ, `SHA256SUMS.txt` ચકાસણી અને વન-ક્લિક અપડેટ.
- **વિઝ્યુઅલ સુધારા અને Diff**: macOS વ્હાઇટ-ફ્લેશ દૂર, Windows HiDPI ગોળાકાર ખૂણા સુધારાયા અને 2-પેકેજ Diff. વિગતો: [CHANGELOG.md](CHANGELOG.md).

---

## વન-લાઇન ઇન્સ્ટોલેશન

### macOS (RustyFiles અને Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles અને Explorer)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (root વગર, `x86_64` અને `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

સોર્સમાંથી બિલ્ડ: `bash scripts/install-linux.sh --from-source` · અનઇન્સ્ટોલ: `--uninstall`.

---

## CLI અને ટેસ્ટ્સ

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## લાઇસન્સ

[MIT](LICENSE)
