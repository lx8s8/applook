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
  <b>Português (Brasil)</b> ·
  <a href="README.ru.md">Русский</a> ·
  <a href="README.tr.md">Türkçe</a>
</p>

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX, and Console Game Packages" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Pré-visualização instantânea com <kbd>Espaço</kbd> e miniaturas de ícones para pacotes móveis, desktop e jogos de console.</b><br>
  Um núcleo único em Rust puro com <b>14 idiomas integrados</b> para <b>macOS</b>, <b>Windows</b> e <b>Linux</b>.<br>
  Funciona nativamente com <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder, Explorador do Windows e gerenciadores Linux (Nautilus / Dolphin / Thunar / Nemo).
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

## Formatos suportados (30+)

| Plataforma | Extensões | Detalhes extraídos |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nome, ID, versão, SDKs, **divisão de tamanho**, abas ABI `.so` e **alinhamento 16 KB (Android 15+)**, **3.000+ regras LibChecker offline**, componentes e `exported`, **permissões por risco**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`)**, **Adaptive Icons e `<vector>`**, AAR |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nome, Bundle ID, versão, **Mach-O checksec (arquiteturas, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG e `Assets.car` (BOM/LZFSE)**, perfis, **macOS XAR `.pkg`** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Metadados Stage/FA, **nome real via `resources.index` (RestoolV2)**, `.app`/`.hsp`, permissões, ELF `.so` e ícone |
| **Linux / Tweak iOS** | `.deb` | Parser `ar`+`tar` (`gz`/`xz`/`zst`) em Rust puro, `control`, **detecção de Tweaks Jailbreak (`MobileSubstrate` e Rootless `/var/jb`)** |
| **Windows / Pacotes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nome, editor, versão, arquiteturas, OS alvo, Capabilities, divisão e logotipo |
| **Jogos de console** | `.pkg` (PS3/PS4/PS5), `.exfat`, `.ffpfsc`, `.nsp`, `.xci`, `.xex`, STFS (`CON`/`LIVE`/`PIRS`), `.iso` de jogos (PS2/PS3/Xbox 360), pastas extraídas (PS5 / PS3 / Wii U NUS / Xbox 360 GOD) | **Diferenciação por magic bytes em `.pkg` e `.iso`** (ISOs comuns de SO permanecem intactas), **layout em 2 colunas + 5 abas (Info / Files / Images / Trophies / Details)**, descriptografia de troféus PS4/PS5 (ESFM), Switch `.nsp`/`.xci` (`prod.keys`), cartão PNG 1200×630 e renomeação em lote |

## Destaques da v0.4.0

- **Inspetor de jogos de console**: Suporte offline completo para PS5/PS4/PS3/PS2, Nintendo Switch, Wii U NUS e Xbox 360 com capa, troféus, galeria e cartão de compartilhamento.
- **Suporte completo ao Linux (sem GTK/WebKit)**: Binário único `applook-linux` atuando como thumbnailer freedesktop (Nautilus, Dolphin, Thunar, Nemo, RustyFiles) e painel local sem piscar.
- **Renomeação em lote e reversão**: Modelos personalizáveis (`{title} [{tid}] [v{version}]`) com logs JSONL de rollback.
- **Atualizador automático integrado (macOS e Windows)**: Verificação no GitHub Releases com `SHA256SUMS.txt` e atualização em um clique.
- **Acabamento visual e Diff**: Troca sem flash branco no macOS, cantos arredondados nítidos no Windows HiDPI e modo Diff. Veja [CHANGELOG.md](CHANGELOG.md).

---

## Instalação em uma linha

### macOS (RustyFiles e Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

### Windows (RustyFiles e Explorador)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

### Linux (sem root, `x86_64` e `arm64`)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-linux.sh | bash
```

Compilar do código-fonte: `bash scripts/install-linux.sh --from-source` · Desinstalar: `--uninstall`.

---

## CLI e testes

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo run -p applook-cli -- --batch-rename /path/to/games --pattern "{title} [{tid}] [v{version}]"
cargo test --workspace
```

## Licença

[MIT](LICENSE)
