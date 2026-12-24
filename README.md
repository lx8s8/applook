<p align="center">
  <b>English</b> ·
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
  <a href="README.tr.md">Türkçe</a>
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Instant <kbd>Space</kbd> preview &amp; icon thumbnails for mobile and desktop app packages.</b><br>
  One pure-Rust core powering native Quick Look extensions for <b>macOS</b> and <b>Windows</b>.<br>
  Built to work seamlessly with <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, and Windows File Explorer.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>16+</h3>Package formats<br><sub>APK, AAB, IPA, HAP, MSIX…</sub></td>
    <td align="center" width="25%"><h3>0 deps</h3>No external tools<br><sub>No aapt, bundletool, or OpenSSL</sub></td>
    <td align="center" width="25%"><h3>macOS 15+</h3>Modern <code>.appex</code><br><sub>Data-based QLPreview &amp; Thumbnail</sub></td>
    <td align="center" width="25%"><h3>RustyFiles</h3>Ready out of the box<br><sub>macOS Quick Look &amp; Win QuickLook</sub></td>
  </tr>
</table>

---

## Supported Formats

| Platform | Extensions | Extracted Details |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | App name &amp; package ID, version name/code, min/target/compile SDK, ABIs, permissions, required/optional features, launcher activity &amp; component counts, `debuggable` warning, APK signature schemes (`v1`/`v2`/`v3`/`v3.1`) &amp; X.509 certificate fingerprints (SHA-256), AAB Protobuf manifest/resources &amp; dynamic modules, split APK list, high-DPI &amp; Adaptive Icon fallback |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | App name &amp; Bundle ID, version/build, minimum OS, SDK, device families, extension point, **automatic iOS CgBI PNG decoding**, `embedded.mobileprovision` (type, team, UUID, expiration status, provisioned devices, developer X.509 certificates), Entitlements, App Transport Security (ATS), `iTunesMetadata.plist`, Archive Notes, locales |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) &amp; FA (`config.json`) bundle name, version, API level, module type, device types, permissions, native ABIs, icon |
| **Windows &amp; Packages** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Package/app name, publisher, version, architectures, target OS versions, capabilities, logo icon, description &amp; metadata |

---

## Architecture

```text
applook/
├── crates/
│   ├── applook-core/          # Pure Rust parsers (AXML, ARSC, AAB Protobuf, Plist, CgBI PNG, X.509) + HTML renderer + C FFI
│   └── applook-cli/           # CLI inspector (summary, JSON, HTML preview export, icon extraction)
├── macos/                     # macOS host app + modern Quick Look .appex (QLPreview + QLThumbnail)
│   ├── project.yml            # XcodeGen specification
│   └── scripts/build.sh       # One-command build for AppLook.app
├── windows/                   # Native WPF plugin (.qlplugin) for QL-Win/QuickLook & RustyFiles
│   ├── QuickLook.Plugin.AppLook/
│   └── scripts/build-qlplugin.ps1
└── .github/workflows/build.yml # Cross-platform CI (macOS Universal + Windows x64/ARM64)
```

---

## Installation &amp; Usage

### macOS (Works with RustyFiles macOS &amp; Finder)

RustyFiles for macOS delegates <kbd>Space</kbd> previews directly to macOS `QLPreviewPanel`. Installing `AppLook.app` enables instant previews and real app icons in both **RustyFiles** and **Finder**.

**Prerequisites:** Rust (`cargo`), Xcode, and `xcodegen` (`brew install xcodegen`).

```bash
# 1. Build for host arch (or set UNIVERSAL=1 for Apple Silicon + Intel)
./macos/scripts/build.sh

# 2. Install and launch once to register the Quick Look extensions
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

3. Open **System Settings › General › Login Items &amp; Extensions › Quick Look**, and enable **AppLook Preview** and **AppLook Thumbnail**.
4. If macOS caches old previews, refresh with:
   ```bash
   qlmanage -r && qlmanage -r cache
   ```

> **Custom CSS:** Place your own stylesheet at `~/Library/Containers/com.applook.AppLook.QLPreview/Data/Documents/custom.css` to customize the preview appearance.

---

### Windows (Works with RustyFiles Windows &amp; Explorer)

RustyFiles for Windows natively integrates with [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).

**Prerequisites:** Rust (`cargo`) and .NET SDK (8.0+ with .NET Framework 4.6.2 targeting pack).

```powershell
# 1. Build applook_core.dll + WPF plugin and pack .qlplugin (-Arch x64 | arm64 | both)
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

2. Ensure [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) is installed and running.
3. Select `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, press <kbd>Space</kbd>, click **Install**, and restart QuickLook.
4. In **RustyFiles**, enable **Settings › DirectLook › Space opens QuickLook**.

---

## CLI Debugging &amp; Testing

```bash
# Inspect any supported package
cargo run -p applook-cli -- /path/to/app.apk

# Export JSON, HTML preview, and normalized PNG icon
cargo run -p applook-cli -- /path/to/app.aab --json --html /tmp/preview.html --icon /tmp/icon.png

# Run full integration tests (binary APK, Protobuf AAB, APKM, CgBI IPA, HAP, MSIX, NUPKG, C FFI)
cargo test --workspace
```

## Acknowledgements

Inspired by [QLAppBundle](https://github.com/relikd/QLAppBundle), [RustyFiles](https://github.com/gelenmedya/rustyfiles), and [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).

## License

[MIT](LICENSE)
