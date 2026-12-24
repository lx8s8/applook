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

<img alt="AppLook: Instant Spacebar Preview for APK, AAB, IPA, HAP, MSIX on macOS and Windows" src="docs/readme/cover.png" width="100%">

<p align="center">
  <img alt="AppLook Icon" src="assets/applook-icon.png" width="96">
</p>

<h1 align="center">AppLook</h1>

<p align="center">
  <b>Pré-visualização instantânea com <kbd>Espaço</kbd> e miniaturas de ícones para pacotes móveis e desktop.</b><br>
  Um núcleo em Rust puro com <b>14 idiomas integrados</b> para <b>macOS</b> e <b>Windows</b>.<br>
  Funciona perfeitamente com <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder e Explorador do Windows.
</p>

<p align="center">
  <a href="https://github.com/lx8s8/applook/actions"><img alt="CI Build" src="https://img.shields.io/github/actions/workflow/status/lx8s8/applook/build.yml?label=build&labelColor=232326"></a>
  <img alt="macOS 13+ Apple Silicon & Intel" src="https://img.shields.io/badge/macOS_13%2B-Apple_Silicon_%7C_Intel-3d3d44?labelColor=232326">
  <img alt="Windows x64 & ARM64" src="https://img.shields.io/badge/Windows-x64_%7C_ARM64-3d3d44?labelColor=232326">
  <img alt="Pure Rust Core" src="https://img.shields.io/badge/Core-Pure_Rust-ff6a1a?labelColor=232326">
  <a href="LICENSE"><img alt="MIT License" src="https://img.shields.io/badge/license-MIT-3d3d44?labelColor=232326"></a>
</p>

---

## Formatos suportados (21+)

| Plataforma | Extensões | Detalhes extraídos |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk`, `.aar` | Nome, ID do pacote, versão, SDK, **barra de composição de tamanho**, abas por ABI para `.so` + **alinhamento 16 KB (Android 15+)**, **3.000+ regras offline do LibChecker com modais clicáveis**, componentes &amp; `exported`, **permissões por nível de risco e busca offline**, **APK Signing Block (`v1`/`v2`/`v3`/`v3.1`) com cópia de SHA-256/SHA-1/MD5**, **Adaptive Icon e rasterização de `<vector>`**, AAR (`classes.jar`/`proguard.txt`/`R.txt`/`prefab`) |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile`, `.pkg` | Nome, Bundle ID, versão, composição de tamanho, **análise Mach-O (arquiteturas, FairPlay, PIE, Swift/ObjC, dylibs)**, `Frameworks`/`PlugIns`/`Watch`, **iOS 17+ `PrivacyInfo.xcprivacy`**, **CgBI PNG e extração `Assets.car` (BOM/LZFSE)**, perfis &amp; certificados, **`.pkg` XAR macOS (`Distribution`/`PackageInfo`/auditoria de scripts e assinatura)** |
| **HarmonyOS** | `.hap`, `.hap.1`, `.hsp`, `.app` | Metadados Stage/FA, **nome real via `resources.index` binário (RestoolV2)**, pacotes `.app` e `.hsp`, permissões, ELF `.so` e ícone |
| **Linux / iOS Tweak** | `.deb` | Parser puro em Rust `ar` + `tar` (`gz`/`xz`/`zst`): metadados `control`, dependências, alerta de scripts, **detecção de tweaks iOS (`MobileSubstrate` e Rootless `/var/jb`, `.dylib` e filtros `.plist`)** |
| **Windows e Pacotes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nome, editor, versão, arquiteturas, capacidades, composição de tamanho e logotipo |

## Destaques da v0.3.0

- **Modo Diff (comparar dois pacotes)**: Arraste dois arquivos para a janela (ou **Diff…** / `applook-cli --diff old new`) para comparar tamanho, assinatura, permissões, SDKs, `.so` e componentes `exported`.
- **Ações rápidas**: Cópia em um clique de SHA-256/SHA-1/MD5; exportação de ícone `.png`, relatório `.md` ou `.json`; **ADB Install** em um clique no macOS.
- **Miniaturas no Windows Explorer / RustyFiles**: Extensão COM HKCU sem administrador (`applook_thumb.dll`) com ícones arredondados e selo de formato.

---

## Instalação em uma linha

### macOS (RustyFiles e Finder)

```bash
curl -fsSL https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-macos.sh | bash
```

Ou baixe **`AppLook-macOS-universal.dmg`** em [GitHub Releases](https://github.com/lx8s8/applook/releases) e dê duplo clique em **`Install & Enable Quick Look.command`** (build local: `./macos/scripts/build.sh --install`).

### Windows (RustyFiles e Explorador)

```powershell
irm https://raw.githubusercontent.com/lx8s8/applook/main/scripts/install-windows.ps1 | iex
```

Instala `QuickLook.Plugin.AppLook.qlplugin` e registra automaticamente a extensão de miniaturas do Windows (HKCU). No **RustyFiles**, ative **Settings › DirectLook › Space opens QuickLook**.

---

## CLI e testes

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html --md /tmp/report.md --icon /tmp/icon.png
cargo run -p applook-cli -- --diff /path/to/old.apk /path/to/new.apk --html /tmp/diff.html
cargo test --workspace
```

## Licença

[MIT](LICENSE)
