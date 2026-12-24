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
  <b>Mobil ve masaüstü uygulama paketleri için anında <kbd>Boşluk</kbd> önizlemesi ve uygulama simgesi küçük resimleri.</b><br>
  <b>macOS</b> ve <b>Windows</b> için tek bir saf Rust çekirdeğiyle çalışan yerel Quick Look eklentisi.<br>
  <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder ve Windows Dosya Gezgini ile sorunsuz çalışır.
</p>

---

## Desteklenen Formatlar

| Platform | Uzantılar | Çıkarılan Bilgiler |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | Uygulama adı, paket kimliği, sürüm/kod, min/target/compile SDK, ABI mimarileri, izinler, özellikler, Launcher Activity ve bileşen sayıları, `debuggable` uyarısı, imza şemaları (`v1`/`v2`/`v3`/`v3.1`) ve X.509 sertifika özeti (SHA-256), AAB Protobuf manifest/kaynaklar ve dinamik modüller, bölünmüş APK listesi, simgeler |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | Uygulama adı, Bundle ID, sürüm/derleme, minimum OS, SDK, cihaz aileleri, uzantı noktası, **otomatik iOS CgBI PNG çözme**, `embedded.mobileprovision` (profil türü, ekip, UUID, bitiş durumu, cihazlar, geliştirici sertifikaları), Entitlements, ATS, `iTunesMetadata.plist`, arşiv notları, diller |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) ve FA (`config.json`) paket adı, sürüm, API seviyesi, modül türü, izinler, ABI ve simge |
| **Windows &amp; Paketler** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Paket adı, yayıncı, sürüm, mimariler, hedef OS sürümleri, yetenekler, logo ve açıklama |

---

## Derleme ve Kurulum

### macOS (RustyFiles macOS ve Finder)

Gereksinimler: Rust (`cargo`), Xcode ve `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

**Sistem Ayarları › Genel › Oturum Açma Öğeleri ve Uzantılar › Göz At (Quick Look)** bölümünden **AppLook Preview** ve **AppLook Thumbnail** uzantılarını etkinleştirin.

### Windows (RustyFiles Windows ve Dosya Gezgini)

Gereksinimler: Rust (`cargo`) ve .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) uygulamasını kurup çalıştırın.
2. `windows\dist\QuickLook.Plugin.AppLook.qlplugin` dosyasını seçip <kbd>Boşluk</kbd> tuşuna basın, **Install** seçeneğine tıklayın ve QuickLook'u yeniden başlatın.
3. **RustyFiles** içinde **Settings › DirectLook › Space opens QuickLook** ayarını açın.

---

## CLI ve Testler

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Lisans

[MIT](LICENSE)
