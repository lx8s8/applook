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
  <a href="README.ar.md">العربية</a> ·
  <a href="README.pt-BR.md">Português (Brasil)</a> ·
  <a href="README.ru.md">Русский</a> ·
  <b>Türkçe</b>
</p>

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Mobil, masaüstü ve konsol oyunu paketleri için anında <kbd>Boşluk</kbd> önizleme ve simge küçük resimleri.</b><br>
  <b>14 yerleşik arayüz dili</b> ile <b>macOS</b>, <b>Windows</b> ve <b>Linux</b> için tek saf Rust çekirdeği.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows Dosya Gezgini ve Linux dosya yöneticileri (Nautilus / Dolphin / Thunar / Nemo) ile uyumludur.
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

## Desteklenen Formatlar (30+)

| Platform | Uzantılar | Çıkarılan Bilgiler |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Uygulama adı, paket kimliği, sürüm, SDK, **boyut dağılımı**, ABI sekmeli `.so` ve **Android 15+ 16 KB hizalama**, **3.000+ çevrimdışı LibChecker kuralı**, bileşenler ve `exported`, **risk dereceli izinler**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons ve `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Ad, Bundle ID, sürüm, **Mach-O checksec (mimariler, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG ve `Assets.car` (BOM/LZFSE)**, profiller, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA meta verileri, **`resources.index` (RestoolV2) üzerinden gerçek uygulama adı**, `.app`/`.hsp`, izinler, ELF `.so` ve simge |
| **Linux / iOS Tweak** | `.deb` | Saf Rust `ar`+`tar` (`gz`/`xz`/`zst`) ayrıştırıcı, `control`, **Jailbreak Tweak tespiti (`MobileSubstrate` ve Rootless `/var/jb`)** |
| **Windows / Paketler** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Ad, yayıncı, sürüm, mimariler, hedef OS, Capabilities, boyut dağılımı ve logo |
| **Konsol Oyunları** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), oyun `.iso` (PS2/PS3/Xbox 360), çıkarılmış klasörler (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **macOS ve PlayStation `.pkg` dosyalarını otomatik ayırt etme** (standart OS ISO dosyaları etkilenmez), **2 sütunlu kapak + 5 sekme (Info / Files / Images / Trophies / Details)**, PS4/PS5 kupaları ve simgeleri, Switch `.nsp`/`.xci` (`prod.keys`), PNG paylaşım kartı ve toplu yeniden adlandırma |

## v0.4.0 Yenilikleri

- **Konsol Oyunu İnceleyici**: PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS ve Xbox 360 için tam çevrimdışı analiz, kupa listesi, galeri ve paylaşım kartı.
- **Tam Linux Desteği (GTK/WebKit Bağımlılığı Yok)**: Tek `applook-linux` ikilisi ile freedesktop küçük resim üreticisi (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) ve titreşimsiz yerel önizleme paneli.
- **Toplu Yeniden Adlandırma ve Geri Alma**: Özelleştirilebilir şablonlar (`{title} [{tid}] [v{version}]`) ve otomatik JSONL geri alma günlüğü.
- **Yerleşik Otomatik Güncelleyici (macOS ve Windows)**: GitHub Releases denetimi, `SHA256SUMS.txt` doğrulaması ve tek tıkla güncelleme.
- **Görsel İyileştirmeler ve Diff**: macOS'ta beyaz parlamasız geçiş, Windows HiDPI yuvarlatılmış köşe düzeltmesi ve 2 paketli Diff. Ayrıntılar: [CHANGELOG.md](CHANGELOG.md).

---

## Tek Satırda Kurulum

### macOS (RustyFiles ve Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles ve Gezgin)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (root gerekmez, `x86_64` ve `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Kaynaktan derleme: `bash scripts/install-linux.sh --from-source` · Kaldırma: `--uninstall`.

---

## CLI ve Testler

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Lisans

[MIT](LICENSE)
