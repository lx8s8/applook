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
  <b>Pré-visualização instantânea com <kbd>Espaço</kbd> e miniaturas de ícones para pacotes de aplicativos móveis e desktop.</b><br>
  Um núcleo puro em Rust para extensões nativas do Quick Look no <b>macOS</b> e <b>Windows</b>.<br>
  Funciona perfeitamente com <a href="https://github.com/gelenmedya/rustyfiles">RustyFiles</a>, macOS Finder e Explorador de Arquivos do Windows.
</p>

---

## Formatos suportados

| Plataforma | Extensões | Dados extraídos |
| :--- | :--- | :--- |
| **Android** | `.apk`, `.apk.1`, `.aab`, `.apkm`, `.apks`, `.xapk` | Nome, ID do pacote, versão/código, min/target/compile SDK, ABIs, permissões, recursos, Launcher Activity e contagem de componentes, alerta `debuggable`, assinaturas (`v1`/`v2`/`v3`/`v3.1`) e certificados X.509 (SHA-256), manifesto Protobuf AAB e módulos dinâmicos, APKs divididos e ícones |
| **Apple** | `.ipa`, `.tipa`, `.xcarchive`, `.appex`, `.mobileprovision`, `.provisionprofile` | Nome, Bundle ID, versão/build, OS mínimo, SDK, dispositivos, extensão, **decodificação automática de PNG CgBI do iOS**, `embedded.mobileprovision` (tipo, equipe, UUID, expiração, dispositivos, certificados), Entitlements, ATS, `iTunesMetadata.plist`, notas de arquivo e idiomas |
| **HarmonyOS** | `.hap`, `.hap.1` | Stage (`module.json`) e FA (`config.json`), nome, versão, API, tipo de módulo, permissões, ABIs e ícone |
| **Windows e pacotes** | `.msix`, `.appx`, `.msixbundle`, `.appxbundle`, `.nupkg`, `.snupkg` | Nome, editor, versão, arquiteturas, versões do OS, capacidades, logo e descrição |

---

## Compilação e instalação

### macOS (RustyFiles macOS e Finder)

Pré-requisitos: Rust (`cargo`), Xcode e `xcodegen` (`brew install xcodegen`).

```bash
./macos/scripts/build.sh
cp -R macos/build/AppLook.app /Applications/AppLook.app
open /Applications/AppLook.app
```

Ative **AppLook Preview** e **AppLook Thumbnail** em **Ajustes do Sistema › Geral › Itens de Início e Extensões › Visualização Rápida**.

### Windows (RustyFiles Windows e Explorador)

Pré-requisitos: Rust (`cargo`) e .NET SDK (8.0+).

```powershell
.\windows\scripts\build-qlplugin.ps1 -Arch x64
```

1. Instale e execute o [QL-Win/QuickLook](https://github.com/QL-Win/QuickLook).
2. Selecione `windows\dist\QuickLook.Plugin.AppLook.qlplugin`, pressione <kbd>Espaço</kbd>, clique em **Install** e reinicie o QuickLook.
3. No **RustyFiles**, habilite **Settings › DirectLook › Space opens QuickLook**.

---

## CLI e testes

```bash
cargo run -p applook-cli -- /path/to/app.apk --json --html /tmp/preview.html
cargo test --workspace
```

## Licença

[MIT](LICENSE)
