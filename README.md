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
    <td align="center" width="25%"><h3>30+</h3>Supported formats<br><sub>APK, IPA, HAP, PKG, NSP, XCI, ISO…</sub></td>
    <td align="center" width="25%"><h3>Offline</h3>Self-contained Rust core<br><sub>Built-in SDK rules · 14 locales</sub></td>
    <td align="center" width="25%"><h3>Cross-Platform</h3>macOS / Win / Linux<br><sub>Game cards · Batch rename · Diff</sub></td>
    <td align="center" width="25%"><h3>Seamless</h3>Works out of the box<br><sub>RustyFiles · Finder · Explorer · Nautilus</sub></td>
  </tr>
</table>

---

## Supported Formats

| Platform | Extensions | Extracted Details |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | App info, version &amp; SDKs, **size breakdown bar**, ABIs &amp; 64-bit check, **native `.so` view by ABI with Android 15+ 16 KB alignment check**, **3,000+ built-in offline SDK/framework rules (click for details)**, components &amp; `exported` flags, **risk-tiered permissions &amp; search**, MultiDex, AGP version, **signing certs (`v1`–`v3.1`) with one-click hash copy**, **Adaptive &amp; vector icon rendering**, AAR inspection |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | App info, Bundle ID, version &amp; OS targets, **size breakdown**, **binary analysis (architectures, encryption status, PIE, Swift/ObjC, linked dylibs)**, embedded extensions &amp; Watch apps, **iOS privacy manifest (`PrivacyInfo`)**, risk-tiered permissions, **HD icon extraction (`CgBI` &amp; `Assets.car`)**, provisioning profiles &amp; certs, Entitlements, ATS, **macOS `.pkg` components, install-script notices &amp; certs** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Stage / FA metadata, **localized app name lookup**, `.app` &amp; `.hsp` modules, API level, device types, risk-tiered permissions, native `.so` &amp; icon |
| **Linux / iOS Tweak** | `.deb` | Package metadata, dependencies &amp; install-script notices; **iOS Jailbreak tweak detection (injection targets &amp; dylib info)** |
| **Windows &amp; Packages** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Package/app name, publisher, version, architectures, target OS, capabilities, size breakdown &amp; icon |
| **Console Games** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), game `.iso` (PS2/PS3/Xbox 360), extracted folders (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Auto-distinguishes macOS vs PlayStation `.pkg` (leaves standard OS `.iso` untouched)**, **two-column cover view (Info / Files / Images / Trophies / Details)**, PS4/PS5 trophy list &amp; icon extraction, PS5 `.ffpfsc` compressed images, Switch `.nsp`/`.xci` (supports user-supplied `prod.keys` for covers &amp; titles), offline share card PNG export, batch rename &amp; undo |

## Highlights in v0.4.0

- **Console Game Inspector**: Offline inspection for PS5/PS4/PS3/PS2, Nintendo Switch, Wii U, and Xbox 360 packages, disc images, and folders—with cover art, trophies, image galleries, share card export, and automatic `.pkg` / `.iso` detection (standard OS `.iso` files remain untouched).
- **Full Linux Support**: Single standalone `applook-linux` binary (no extra GUI toolkit required) providing file-manager thumbnails (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) and a lightweight local preview window with `←`/`→` switching, Diff, rename/undo, and export—plus a rootless one-line installer for `x86_64` and `arm64`.
- **Batch Rename &amp; Undo**: Rename single files or folders with customizable templates (`{title} [{tid}] [v{version}]`) in the macOS **Batch Rename** window, Linux preview, or CLI (`--batch-rename` / `--revert`), with automatic rollback logs.
- **Built-in Updater (macOS &amp; Windows)**: Periodic GitHub Releases check with release notes, integrity verification, and one-click update &amp; relaunch.
- **Visual Polish**: Eliminated white flashes and bottom whitespace when switching previews on macOS; fixed rounded-corner rendering on Windows high-DPI displays.
- **Standalone Apps, Diff &amp; 14 Locales**: Standalone macOS &amp; Windows (`AppLook.exe`) apps with two-package Diff, one-click `ADB Install`, PNG/Markdown/JSON export, and 14 built-in languages. See [CHANGELOG.md](CHANGELOG.md) for full release history.

---

## Architecture

```text
applook/
├── crates/
│   ├── applook-core/          # Pure Rust core engine (mobile / desktop / console game parsers) + Diff + thumbnail renderer + HTML/MD export + C FFI
│   ├── applook-cli/           # CLI tool (summary, JSON, HTML, Markdown report, icon export, --diff, --batch-rename)
│   ├── applook-linux/         # Linux file-manager thumbnailer + lightweight local preview window
│   └── applook-win-thumb/     # Windows Explorer thumbnail extension (rounded icon + format badge)
├── linux/                     # Linux MIME definitions, thumbnailer config, desktop entry, KDE Dolphin menu
├── macos/                     # macOS host app + Quick Look preview & thumbnail extensions
├── windows/                   # Standalone Windows app (AppLook.exe) + QL-Win/QuickLook plugin (.qlplugin)
└── .github/workflows/         # Cross-platform CI builds (macOS / Windows / Linux) + periodic ruleset sync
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
4. In **RustyFiles**, enable **Settings › DirectLook › Space opens QuickLook** (or open **AppLook › Integration…** for live status and one-click setup).

---

### Linux (GNOME / KDE / XFCE / Cinnamon / RustyFiles)

AppLook for Linux ships as a single standalone Rust binary (`applook-linux`, no extra desktop toolkit required) that acts as both a **file-manager thumbnailer** (`applook-thumbnailer`) and a lightweight **local preview window** (`←`/`→` folder browsing, two-package Diff, rename &amp; undo, PNG/Markdown/JSON export, and update checks).

#### Option 1: One-Line Rootless Install (Recommended, `x86_64` &amp; `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

> Installs cleanly to `~/.local/bin` and `~/.local/share` (no `sudo` required): registers file type detection (including PlayStation, Switch, and Xbox 360 formats; non-game `.iso` files automatically fall back to your system icon), file-manager thumbnails, "Open With" launcher, and KDE Dolphin right-click menu.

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
