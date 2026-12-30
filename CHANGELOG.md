# Changelog

All notable changes to **AppLook** are documented in this file.

## [0.4.2] - 2026-12-30

### Added & Improved
- **Nintendo Switch Online Cover, eShop Gallery & Persistent Cache**: Added non-blocking background fetching of official 512×512 covers, 1920×1080 banners, up to 4 eShop screenshots, and game metadata (publisher, release date, languages, genres) with local disk caching (`%LOCALAPPDATA%\AppLook\cache\switch\`), multi-process atomic writes, partial-cache auto-backfill, 10-minute 404 negative cache, Base/Update/DLC Title ID mapping, and non-destructive incremental UI updates in QuickLook (preserving `Files`/`Details` scroll & filter state).
- **Analytic SDF Vector Thumbnail Badges & 16px Small-Icon Support**: Replaced blocky 5×7 pixel bitmap text in `applook-core` thumbnails with a zero-dependency analytic SDF vector stroke engine + dual-SDF anti-aliased white pill borders and soft drop shadow (razor-sharp from 48px to 512px), lowered Windows `ThumbnailCutoff` to `1` (`16×16`) and expanded `applook_thumb.dll` range to `16–512px` so desktop/Explorer thumbnails stay visible when zoomed small, and wired AppContainer-safe Switch cache lookup + `SHChangeNotify` live thumbnail refresh.
- **Standalone Windows App (`AppLook.exe`) Enhancements**: Added inline single-file preview (images, pretty-printed JSON/XML, Hex dump) & raw entry extraction in `Files` tab via `applook_extract_game_entry`, plus **Import `prod.keys`** (with automatic AppContainer ACL) and **Batch Pre-cache Switch ROM Folder** tools inside Integration Settings.
- **Switch Parser & Cross-Platform Fixes**: Fixed Windows `USERPROFILE` & emulator `prod.keys` discovery, semver `[v2.1.0]` filename parsing, `logo/NintendoLogo.png` exclusion, dummy all-zero/all-F Title ID filtering, parent-folder Title ID retention in `IStream::Stat`, and macOS/Linux CORS-safe Switch cover fallback in `render_game.rs`.

## [0.4.1] - 2026-12-30

### Added & Improved
- **PS5 UCP v1 Trophy Parser & Two-Column Trophy Workbench**: Fixed PS5 `trophy00.ucp` entry table parsing (`0x60` table offset + `tropconf.json` / multi-language `tropmeta_<lang>.json` join), prioritized `trophy*.ucp` over `uds00.ucp`, added Base/DLC trophy group folding, live trophy language switching, grade filters, group cover + large selected trophy icon preview, and one-click export of all full-resolution trophy PNG icons and text lists (`applook_export_trophy_icons`).
- **4K Artwork Preview, Lightbox & Lossless Export**: Raised PS4/PS5 media extraction limit from 8 MB to 32 MB (unlocking 4K `pic0/pic1/pic2.png`), added fast JPEG preview compression (3.6×–4.5× smaller JSON/HTML payload while keeping lossless original exports), DDS header codec/resolution inspection (`DDS · BC7 3840×2160`), full-screen image Lightbox with keyboard navigation & clipboard copy, and one-click export of single or all original images.
- **Files & Details Folding, Live File Preview & Raw Extraction**: Added collapsible directory/system groups in `Files`, prefix-based auto-folding in `Details` (collapsing long `ageLevel` sections by default), proportional file size bars, sorting, inline preview (PNG/JPG images, pretty-printed JSON/XML, binary Hex dump), and direct raw file extraction (`applook_extract_game_entry`).
- **Unified Light/Dark Theme & Collapsible Cover Sidebar**: Unified left cover pane and right workspace colors across both light and dark modes (fixing the dark-left / white-right mismatch in Light mode), added a **Hide/Show Cover** toggle button, and upgraded Windows QuickLook game layout to stretch smoothly across the full window viewport.

## [0.4.0] - 2026-12-30

### Added
- **Console Game Package Inspector (Pure Rust)**: Full offline support for PlayStation 5/4/3/2 (`.pkg`, `.exfat`, `.ffpfsc`, `.iso`, extracted folders), Nintendo Switch (`.nsp`, `.xci` with `*.cnmt.xml` and user-supplied `prod.keys` binary `*.cnmt.nca` / Control NCA decryption), Wii U NUS folders, and Xbox 360 (`CON`/`LIVE`/`PIRS` STFS, `.xex`, GOD folders, `.iso`).
- **Magic-Byte `.pkg` & `.iso` Disambiguation**: Distinguishes macOS XAR `.pkg` (`xar!`) from PlayStation `.pkg` (`\x7fFIH`/`\x7fLIH`/`\x7fCNT`/`\x7fPKG`) and filters `.iso` by console disc headers so standard OS/data ISOs fall back to native system icons and handlers.
- **Dedicated Two-Column Game Workbench**: Ambient blurred cover art sidebar + 5-tab detail panel (`Info` / `Files` / `Images` / `Trophies` / `Details`), AES-128 ESFM decryption and PNG icon carving for PS4/PS5 `trophy00.ucp` & `trophy00.trp`, plus offline 1200×630 share card PNG export.
- **Full Linux Support (Zero GTK/WebKit Dependencies)**:
  - Shared SDF rounded-icon + format-badge renderer hoisted into `applook-core` for both Windows COM and Linux PNG thumbnails.
  - New `applook-linux` single binary serving as both freedesktop `applook-thumbnailer` (Nautilus, Dolphin, Thunar, Nemo, Caja, RustyFiles) and a zero-flicker loopback desktop preview workbench (sibling `←`/`→` switching, Diff, clean rename & undo, PNG/MD/JSON export, GitHub release check).
  - freedesktop MIME definitions (`linux/applook-mime.xml`), `.thumbnailer`, `.desktop`, KDE Dolphin ServiceMenu, and rootless `scripts/install-linux.sh` (`--file`, `--from-source`, `--uninstall`).
  - GitHub Actions Linux `x86_64` & `arm64` native release builds (`AppLook-Linux-x86_64.tar.gz`, `AppLook-Linux-arm64.tar.gz`).
- **Batch Clean Rename & Undo History**: Customizable template engine (`{title} [{tid}] [v{version}]`) in the macOS **Batch Rename Folder** GUI, Linux workbench, and CLI (`--batch-rename` / `--revert`) with standard JSON undo history stored in the app data directory.
- **Built-in Auto-Updater (macOS & Windows)**: Throttled 24-hour GitHub Releases check, release notes dialog, strict `SHA256SUMS.txt` verification, and one-click download/install/relaunch.

### Fixed & Improved
- **macOS Flicker-Free Preview & Full-Viewport Layout**: Eliminated white flashes on package switches via dual offscreen `WKWebView` swapping, `<meta name="color-scheme" content="light dark">`, unified `860×576` Quick Look window sizing, `100vh` zero-bottom-whitespace game layout, and GPU layer pinning.
- **Windows WPF High-DPI Visual Polish**: Replaced clipped corner chrome on Android ABI tabs, SDK chips, and buttons with crisp rounded `ControlTemplate` borders and `UseLayoutRounding`; fixed `MemoryStream` disposal on base64 image decoding.
- **macOS Installer & DMG Safety**: Gracefully quits running `AppLook` instances before replacing `/Applications/AppLook.app`.
- **Code Quality**: Resolved all `cargo clippy --workspace --all-targets -- -D warnings` lints across the workspace.

## [0.3.2] - 2026-12-24

### Added & Fixed
- **Standalone Windows Desktop App (`AppLook.exe`)**: Added a full Windows WPF + WebView2 standalone app (`windows/AppLook.App`) with drag-and-drop single inspection, two-package Diff, Markdown/JSON/PNG export, ADB Install, file association manager, and integration diagnostics.
- **Windows Installer Improvements**: Improved `scripts/install-windows.ps1` execution-policy handling and de-elevation; trimmed verbose welcome/promo copy for a cleaner UI.

## [0.3.1] - 2026-12-24

### Fixed
- **Windows Explorer Thumbnails in AppContainer Sandbox**: Streamed `IStream` directly in memory inside `applook-win-thumb`, granted `ALL APPLICATION PACKAGES` read/execute ACL automatically, and refreshed Explorer thumbnail cache cleanly.
- **PowerShell 5.1 Compatibility**: Removed UTF-8 BOM and normalized ASCII in `scripts/install-windows.ps1` and `scripts/register-windows-thumbnails.ps1` for `irm | iex`.

## [0.3.0] - 2026-12-24

### Added
- APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) X.509 parsing, package size breakdown bar, HarmonyOS `resources.index` (RestoolV2) real app name lookup, Adaptive Icon & `<vector>` XML rasterization, iOS `Assets.car` (BOM/LZFSE) icon extraction, `.aar`/`.deb` (including iOS Tweak)/macOS XAR `.pkg` inspection.
- Two-package Diff mode, Markdown/JSON/PNG export, one-click macOS ADB Install, Windows HKCU COM thumbnail extension, and 14-language UI & documentation.

## [0.2.0] - 2026-12-24

### Added
- Initial cross-platform release with pure-Rust `applook-core`, macOS Quick Look extensions (`QLPreview` + `QLThumbnail`), Windows `QuickLook.Plugin.AppLook` WPF plugin, 14 built-in UI locales, and automated GitHub Releases CI.
