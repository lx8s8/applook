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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Instant <kbd>Space</kbd> preview &amp; icon thumbnails for mobile, desktop, and console game packages.</b><br>
  One pure-Rust core powering native extensions for <b>macOS</b>, <b>Windows</b>, and <b>Linux</b>.<br>
  Built to work seamlessly with <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Windows File Explorer, and Linux file managers (Nautilus / Dolphin / Thunar / Nemo).
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Linux x86_64 & ARM64" src="https://img.shields.io/badge/Linux-x86__64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>30+</h3>Package &amp; game formats<br><sub>APK, IPA, HAP, PKG, NSP, XCI, ISO…</sub></td>
    <td align="center" width="25%"><h3>0 deps</h3>Pure Rust engine<br><sub>Offline LibChecker-Rules · 14 locales</sub></td>
    <td align="center" width="25%"><h3>mac / Win / Linux</h3>Preview + Thumbnails<br><sub>Game cards · Batch rename · Diff</sub></td>
    <td align="center" width="25%"><h3>RustyFiles</h3>Ready out of the box<br><sub>Finder · Explorer · Nautilus · Dolphin</sub></td>
  </tr>
</table>

---

## Supported Formats

| Platform | Extensions | Extracted Details |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | App name &amp; package ID, version/code, min/target/compile SDK, **package size breakdown bar**, ABIs &amp; Pure 64-bit status, **LibChecker-style ABI-tabbed native `.so` inspection with Android 15+ 16 KB page-size alignment**, **3,000+ embedded offline LibChecker-Rules with clickable bilingual detail modals**, full component breakdown (`exported` flags), **risk-tiered permissions &amp; offline live search**, MultiDex count, AGP version, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509 certificates with SHA-256 / SHA-1 / MD5 copy buttons**, **Adaptive Icon compositing &amp; `<vector>` XML rasterization**, AAR `classes.jar`/`proguard.txt`/`R.txt`/`prefab` |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | App name &amp; Bundle ID, version/build, min OS &amp; SDK, **package size breakdown**, **Mach-O static checksec (architectures, FairPlay encryption / decrypted status, PIE, Swift/ObjC, linked dylibs)**, embedded `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy` audit**, risk-tiered `NS*UsageDescription` permissions, **CgBI PNG decoding &amp; `Assets.car` (BOM/LZFSE) AppIcon extraction**, `embedded.mobileprovision` &amp; X.509 certs, Entitlements, ATS, `iTunesMetadata.plist`, **macOS flat XAR `.pkg` Distribution / `PackageInfo` / install-script audit &amp; signing certs** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage (`module.json`) &amp; FA (`config.json`) bundle name, **real localized app name via binary `resources.index` (RestoolV2)**, `.app` bundle &amp; `.hsp` shared module inspection, API level, device types, risk-tiered permissions, native ELF `.so` &amp; icon |
| **Linux / iOS Tweak** | `.deb` | Pure-Rust `ar` + `tar` (`gz`/`xz`/`zst`) parser: Debian `control` metadata, dependencies, maintainer-script warning, **iOS Jailbreak Tweak detection (`MobileSubstrate` &amp; Rootless `/var/jb`, `.dylib` Mach-O &amp; filter `.plist` targets)** |
| **Windows &amp; Packages** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Package/app name, publisher, version, architectures, target OS versions, capabilities, size breakdown, logo icon, description &amp; metadata |
| **Console Games** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), game `.iso` (PS2/PS3/Xbox 360), extracted folders (PS5 App / PS3 / Wii U NUS / Xbox 360 GOD) | **Magic-byte `.pkg` disambiguation** (`xar!` macOS vs `\x7fFIH`/`\x7fLIH`/`\x7fCNT`/`\x7fPKG` PlayStation), **two-column ambient cover + 5-tab game workbench (Info / Files / Images / Trophies / Details)**, PS4/PS5 `trophy00.ucp` &amp; `trophy00.trp` (AES-128 ESFM decryption + PNG icon carving), PS5 `.ffpfsc` on-demand zlib/zstd block streaming, Switch `.nsp`/`.xci` (`*.cnmt.xml` &amp; binary `*.cnmt.nca`/Control NCA via user-supplied `prod.keys`), offline 1200×630 share card PNG export, clean batch rename + revert logs |

## Highlights in v0.4.0

- **Console Game Inspector &amp; Dedicated Layout**: Full pure-Rust inspection for PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS, and Xbox 360 packages, disc images, and extracted folders—complete with ambient cover art, trophy decryption, image galleries, offline 1200×630 share cards, and automatic `.pkg` / `.iso` magic disambiguation.
- **Full Linux Support (Zero GTK/WebKit Dependencies)**: Single pure-Rust `applook-linux` binary providing freedesktop file-manager thumbnails (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) and a zero-flicker loopback preview workbench with sibling `←`/`→` switching, Diff, rename/undo, and export—plus a rootless one-line installer for `x86_64` and `arm64`.
- **Batch Clean Rename &amp; Revert Logs**: Rename single files or entire folders using customizable templates (`{title} [{tid}] [v{version}]`) in the macOS **Batch Rename Folder** GUI, Linux workbench, or CLI (`--batch-rename` / `--revert`), with automatic JSONL rollback logs.
- **Built-in Auto-Updater (macOS &amp; Windows)**: Throttled background GitHub Releases check with release notes, SHA-256 verification against `SHA256SUMS.txt`, and one-click download/install/relaunch.
- **Cross-Platform Visual Polish**: Eliminated macOS preview-switch white flashes and bottom whitespace with dual-WebView offscreen swapping and `100vh` layout; fixed Windows high-DPI beveled corner artifacts on Android ABI tabs, SDK chips, and buttons.
- **Standalone Apps, Diff &amp; 14 Locales**: Standalone macOS &amp; Windows (`AppLook.exe`) desktop apps with two-package Diff, one-click `ADB Install`, PNG/Markdown/JSON export, and 14 built-in UI languages. See [CHANGELOG.md](CHANGELOG.md) for full release history.

---

## Architecture

```text
applook/
├── crates/
│   ├── applook-core/          # Pure Rust parsers (AXML, ARSC, AAB Protobuf, Vector/SVG, Assets.car, XAR, DEB, APK SigBlock, X.509, RestoolV2, console games) + Diff + shared thumbnail renderer + HTML/MD renderer + C FFI
│   ├── applook-cli/           # CLI inspector (summary, JSON, HTML, Markdown report, PNG icon, --diff, --batch-rename)
│   ├── applook-linux/         # Pure Rust Linux freedesktop thumbnailer + zero-dependency loopback preview workbench
│   └── applook-win-thumb/     # Pure Rust Windows Shell IThumbnailProvider COM DLL (rounded icon + format badge)
├── linux/                     # freedesktop MIME definitions, .thumbnailer, .desktop launcher, KDE Dolphin ServiceMenu
├── macos/                     # macOS host app (Diff, Export, ADB Install, Batch Rename) + modern .appex (QLPreview + QLThumbnail)
├── windows/                   # Standalone Windows desktop app (AppLook.exe: Diff, Export, ADB, Diagnostics) + QL-Win/QuickLook plugin (.qlplugin)
└── .github/workflows/         # Cross-platform CI release (macOS / Windows / Linux) + weekly LibChecker-Rules sync PRs
```

---

## Installation &amp; Usage

### macOS (Works with RustyFiles macOS &amp; Finder)

RustyFiles for macOS delegates <kbd>Space</kbd> previews directly to macOS `QLPreviewPanel`. Installing `AppLook.app` enables instant previews (in **14 built-in UI languages**, auto-following your system locale) and real app icons in both **RustyFiles** and **Finder**.

#### Option 1: One-Line Install (Recommended)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

> Automatically downloads the latest Universal release, installs to `/Applications/AppLook.app`, removes macOS `quarantine`, registers &amp; enables both Quick Look extensions, and resets the thumbnail cache.  
> You can also install a local `.dmg` / `.zip` offline via: `bash scripts/install-macos.sh --file ~/Downloads/AppLook-macOS-universal.dmg`

#### Option 2: DMG Installer

Download **`AppLook-macOS-universal.dmg`** from [GitHub Releases](https://github.com/lx8s8/applook/releases), open it, and double-click **`Install & Enable Quick Look.command`** (or drag `AppLook.app` into `Applications`).

#### Option 3: Build from Source

**Prerequisites:** Rust (`cargo`), Xcode, and `xcodegen` (`brew install xcodegen`).

```bash
# One-command build, install to /Applications/AppLook.app, and register/enable Quick Look extensions
./macos/scripts/build.sh --install

# Or build Universal binary (Apple Silicon + Intel) + DMG
UNIVERSAL=1 ./macos/scripts/build.sh && ./macos/scripts/create-dmg.sh
```

- Open **AppLook.app** and click **"File Associations…"** (`文件关联设置…`) to selectively check which package extensions should open directly with AppLook on double-click (previous default handlers are backed up and can be restored anytime).
- Verify **AppLook Preview** and **AppLook Thumbnail** are enabled in **System Settings › General › Login Items &amp; Extensions › Quick Look**.
- If macOS caches old previews, refresh with:
  ```bash
  qlmanage -r && qlmanage -r cache
  ```

> **Custom CSS:** Place your own stylesheet at `~/Library/Containers/com.applook.AppLook.QLPreview/Data/Documents/custom.css` to customize the preview appearance.

---

### Windows (Standalone Desktop App + RustyFiles Windows &amp; Explorer)

On Windows, AppLook ships both a **standalone desktop app (`AppLook.exe`)** (Start Menu launcher, drag-and-drop inspection, two-package Diff, PNG/Markdown/JSON export, one-click ADB install, file associations, and Windows integration diagnostics) and the **QuickLook Spacebar plugin** for [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) and RustyFiles.

#### Option 1: One-Line PowerShell Install (Recommended — standard non-admin shell)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

> Installs/checks `QL-Win/QuickLook` (via `winget` if missing), installs the standalone **AppLook** desktop app (with Start Menu shortcut), installs `QuickLook.Plugin.AppLook.qlplugin`, and registers the **per-user HKCU Windows Explorer / RustyFiles Thumbnail Extension** (`applook_thumb.dll`, using `-ExecutionPolicy Bypass` so default Windows policy never blocks it, and de-elevating QuickLook if launched from an admin shell). Optional flags: `-SkipDesktopApp`, `-SkipThumbnails`, `-EnableRustyFilesQuickLook`.

#### Option 2: Manual Install or Build from Source

1. Download `AppLook-Windows-App.zip` and `QuickLook.Plugin.AppLook.qlplugin` from [GitHub Releases](https://github.com/lx8s8/applook/releases), or build locally:
   ```powershell
   .\windows\scripts\build-qlplugin.ps1 -Arch x64
   ```
2. Ensure [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook) is installed and running as a **standard (non-admin)** user.
3. Select `QuickLook.Plugin.AppLook.qlplugin`, press <kbd>Space</kbd>, click **Install**, and restart QuickLook.
4. In **RustyFiles**, enable **Settings › DirectLook › Space opens QuickLook** (or open **AppLook › Windows Integration…** for live diagnostics and one-click setup).

---

### Linux (GNOME / KDE / XFCE / Cinnamon / RustyFiles)

AppLook for Linux ships as a single zero-C-dependency pure-Rust binary (`applook-linux`) that acts as both a standard **freedesktop Thumbnailer** (`applook-thumbnailer`) and a standalone local loopback **Preview Workbench** (sibling `←`/`→` navigation, two-package Diff, clean rename &amp; undo, PNG/Markdown/JSON export, and GitHub release check).

#### Option 1: One-Line Rootless Install (Recommended, `x86_64` &amp; `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

> Installs cleanly to `~/.local/bin` and `~/.local/share` (no `sudo` required): registers shared MIME definitions (including magic bytes for PlayStation `.pkg`, `.ffpfsc`, Switch `.nsp`/`.xci`, and Xbox 360 STFS), the freedesktop `.thumbnailer`, desktop "Open With" entry, and KDE Dolphin right-click ServiceMenu. Non-game `.iso` files automatically fall back to your system icon.

#### Option 2: Build from Source or Uninstall

```bash
# Build and install locally with cargo
bash scripts/install-linux.sh --from-source

# Preview a single package (arrow keys browse sibling packages in the same folder)
applook-linux /path/to/game.pkg

# Compare two packages side-by-side
applook-linux --diff /path/to/old.apk /path/to/new.apk

# Uninstall cleanly
bash scripts/install-linux.sh --uninstall
```

> **Custom CSS:** Place your stylesheet at `~/.config/applook/custom.css` to customize the Linux preview workbench appearance.

---

## CLI Debugging &amp; Testing

```bash
# Inspect any supported package
cargo run -p applook-cli -- /path/to/app.apk

# Export JSON, HTML preview, Markdown audit report, and normalized PNG icon
cargo run -p applook-cli -- /path/to/app.aab --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png

# Compare two versions of a package (Diff mode)
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html

# Batch rename a folder of game/app packages (dry-run by default; add --apply to execute, --revert <log> to undo)
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"

# Run full integration tests
cargo test --workspace
```

## Acknowledgements

Inspired by [QLAppBundle](https://github.com/relikd/QLAppBundle), [pkg-viewer](https://github.com/Loopayeh/pkg-viewer), [RustyFiles](https://github.com/gelenmedya/rustyfiles), and [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).

## License

[MIT](LICENSE)
