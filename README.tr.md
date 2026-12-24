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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Mobil ve masaüstü uygulama paketleri için anında <kbd>Boşluk</kbd> önizlemesi ve simge küçük resimleri.</b><br>
  <b>14 yerleşik dil</b> destekli saf Rust çekirdeği ile <b>macOS</b> ve <b>Windows</b> için native eklentiler.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder ve Windows Gezgini ile kutudan çıktığı gibi çalışır.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Desteklenen Formatlar (21+)

| Platform | Uzantılar | Çıkarılan Bilgiler |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Uygulama adı, paket kimliği, sürüm, SDK, **boyut dağılım çubuğu**, ABI sekmeli `.so` analizi + **Android 15+ 16 KB hizalama**, **3.000+ çevrimdışı LibChecker kuralı (tıklanabilir detay pencereleri)**, bileşenler &amp; `exported`, **risk dereceli izinler ve canlı arama**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) SHA-256/SHA-1/MD5 tek tıkla kopyalama**, **Adaptive Icon birleştirme ve `<vector>` dönüştürme**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Uygulama adı, Bundle ID, sürüm, boyut dağılımı, **Mach-O güvenlik analizi (mimariler, FairPlay, PIE, Swift/ObjC, dylib)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG ve `Assets.car` (BOM/LZFSE) simge çıkarma**, profiller ve sertifikalar, **macOS XAR `.pkg` (`Distribution`/`PackageInfo`/kurulum betiği denetimi ve imza)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage/FA verileri, **ikili `resources.index` (RestoolV2) üzerinden gerçek uygulama adı**, `.app` ve `.hsp` paketleri, izinler, ELF `.so` ve simge |
| **Linux / iOS Tweak** | `.deb` | Saf Rust `ar` + `tar` (`gz`/`xz`/`zst`): `control` meta verileri, bağımlılıklar, betik uyarısı, **iOS Tweak algılama (`MobileSubstrate` &amp; Rootless `/var/jb`, `.dylib` ve `.plist` filtreleri)** |
| **Windows ve Paketler** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Paket adı, yayımcı, sürüm, mimariler, yetenekler, boyut dağılımı ve logo |

## v0.3.0 Yenilikleri

- **İki Paket Diff Karşılaştırma**: İki paketi pencereye sürükleyin (veya **Diff…** / `applook-cli --diff old new`) ve boyut farkı, imza değişikliği, izin, SDK, `.so` ve `exported` bileşen farklarını anında görün.
- **Hızlı İşlemler**: SHA-256/SHA-1/MD5 tek tıkla kopyalama; `.png` simge, `.md` denetim raporu veya `.json` dışa aktarma; macOS'ta tek tıkla **ADB Install**.
- **Windows Gezgini / RustyFiles Küçük Resimleri**: Yönetici yetkisi gerektirmeyen HKCU COM uzantısı (`applook_thumb.dll`) ile format rozetli yuvarlatılmış uygulama simgeleri.

---

## Tek Satırda Kurulum

### macOS (RustyFiles ve Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

Veya [GitHub Releases](https://github.com/lx8s8/applook/releases) sayfasından **`AppLook-macOS-universal.dmg`** dosyasını indirip **`Install & Enable Quick Look.command`** dosyasına çift tıklayın (kaynaktan derleme: `./macos/scripts/build.sh --install`).

### Windows (RustyFiles ve Dosya Gezgini)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

`QuickLook.Plugin.AppLook.qlplugin` eklentisini kurar ve Windows küçük resim uzantısını (HKCU) otomatik kaydeder. **RustyFiles** içinde **Settings › DirectLook › Space opens QuickLook** seçeneğini açın.

---

## CLI ve Testler

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Lisans

[MIT](LICENSE)
