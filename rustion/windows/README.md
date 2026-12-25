# Rustion Preview 0.1.0 para Windows x64

Escolha **um** inicializador. Guarde o EXE onde preferir e abra com dois cliques, como usuário comum. No primeiro uso, aguarde a janela de progresso. Reserve 1,5 GB livres e conexão com o GitHub. Use Windows 11 x64 atualizado com curl.exe e tar.exe do sistema. Os EXEs desta prévia não têm assinatura Authenticode.

- `Rustion-Preview-0.1.0-AVX2.exe` requer AVX2, FMA e F16C.
- `Rustion-Preview-0.1.0-AVX512.exe` requer também AVX512F, CD, VL, BW e DQ.

A otimização está no motor. O inicializador roda em x64 básico e verifica as instruções disponíveis antes de criar pastas ou baixar arquivos. O ícone Rustion aparece no EXE. A janela, a barra de tarefas e as páginas internas podem mostrar Thorium.

## O que fica no computador

Cada variante usa `%LOCALAPPDATA%\Rustion\Preview-159.0.8154.74-AVX2` ou a pasta equivalente terminada em `AVX512`. O perfil fica em `Profile` e o motor em `Engine`. Não há instalação global, associação de arquivos, migração de perfil ou troca de navegador padrão. O programa ignora argumentos externos.

O download de 381 MB vem da [release beta M159.0.8154.74 de gz83/thorium](https://github.com/gz83/thorium/releases/tag/M159.0.8154.74). A versão é fixa e não há atualização automática pelo Rustion. Antes de distribuir, avalie se a versão ainda atende aos requisitos de segurança. Para outra versão, confira novamente os ativos e use uma pasta nova.

- [ZIP AVX2](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/Thorium_AVX2_159.0.8154.74.zip) · 381008144 bytes · `939351347d9833abd79dfd21f2a299a3367960f97dbde5921af0a60209e49750`
- [ZIP AVX512](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/Thorium_AVX512_159.0.8154.74.zip) · 380894420 bytes · `ca984eb5d1354ce01aa4d9dae2273e7f321962efe2bd84d13fac359fe3f8d69a`

Os tamanhos e SHA-256 acima vêm da [API oficial da release](https://api.github.com/repos/gz83/thorium/releases/tags/M159.0.8154.74), nos campos size e digest. O inicializador exige HTTPS e verifica o ZIP com BCrypt antes de extrair somente BIN. Verifica também os hashes de thorium.exe e chrome.dll extraídos dos ZIPs validados, inclusive nas aberturas seguintes, sem baixar de novo. Os demais arquivos recebem a verificação do ZIP no primeiro uso. O diretório local deve ser confiável e privado.

A instalação usa trava por variante e renomeia a pasta após a conferência. O programa chama BIN\thorium.exe diretamente com perfil próprio e mantém as opções padrão de sandbox e criptografia. Os BATs portáteis originais desativam a criptografia e o vínculo com a máquina e ficam fora da instalação.

Se a conexão cair, abra novamente. Se a instalação estiver ocupada, aguarde a primeira janela. Se o motor existente falhar na conferência, feche o navegador e renomeie apenas `Engine` para `Engine.old` antes de reabrir. Preserve `Profile`. Para desinstalar, retire o EXE e o motor. Apagar o perfil elimina dados pessoais.

## Compilação cruzada no Linux

Na branch rustion, use Bash, rustup com Rust 1.101.0, rustfmt, Clippy, binutils e os repositórios Ubuntu 26.04 amd64. O exemplo extrai ferramentas temporárias e usa um prefixo Wine descartável para os testes sem rede. O destino final é release/ na raiz. Execute a partir da raiz do repositório.

```bash
set -euo pipefail
cd rustion/windows
export PATH="$HOME/.cargo/bin:$PATH"
export RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo"
d=$(mktemp -d "$PWD/.cross.XXXXXX")
trap 'rm -rf -- "$d"' EXIT
(
  cd "$d"
  curl -fsSL --max-time 300 -o std.xz https://static.rust-lang.org/dist/2026-12-24/rust-std-1.101.0-x86_64-pc-windows-gnu.tar.xz
  echo '5ea6ae34ad54afa4a0c1a754777b1158672b4dba4e6f903f50c8e4d4616b306d  std.xz' | sha256sum -c -
  tar xf std.xz --strip-components=2 --wildcards '*/rust-std-*/lib/*'
  apt-get download binutils-mingw-w64-x86-64 mingw-w64-x86-64-dev mingw-w64-common \
    gcc-mingw-w64-x86-64-posix wine64 libwine wine-common libz-mingw-w64
  for pkg in *.deb; do dpkg-deb -x "$pkg" .; done
  ln -s . usr/share/wine/wine
  mkdir home
)
export HOME="$d/home" WINEPREFIX="$d/prefix" WINEDLLOVERRIDES='mscoree,mshtml='
export PATH="$d/usr/lib/x86_64-linux-gnu/wine:$PATH"
unset DISPLAY WAYLAND_DISPLAY
mkdir -p "$WINEPREFIX/drive_c/windows/system32"
cp "$d/usr/x86_64-w64-mingw32/lib/zlib1.dll" "$WINEPREFIX/drive_c/windows/system32/"
timeout 90 wine cmd /c ver
./build.sh "$d"
timeout 60 wineserver -w
```

O script executa seis testes por variante. Testes completos em Windows x64 com rustc e linker disponíveis, em PowerShell dentro de rustion/windows, usam uma pasta descartável. Baixam dois ZIPs por variante, um para validação independente e outro no teste de instalação. Não iniciam o navegador.

```powershell
$ErrorActionPreference = 'Stop'
$src = (Resolve-Path .\main.rs).Path
$dir = New-Item -ItemType Directory -Path (Join-Path $env:TEMP ([guid]::NewGuid().ToString()))
Push-Location $dir.FullName
try {
  foreach ($cpu in 'AVX2','AVX512') {
    $cfg = @()
    if ($cpu -eq 'AVX512') { $cfg = @('--cfg','avx512') }
    $zip = "Thorium_${cpu}_159.0.8154.74.zip"
    curl.exe -q -fL --max-time 1800 -o $zip "https://github.com/gz83/thorium/releases/download/M159.0.8154.74/$zip"
    if ($LASTEXITCODE) { throw $zip }
    rustc --edition 2021 --test -D warnings @cfg $src -o tests.exe
    if ($LASTEXITCODE) { throw 'rustc' }
    .\tests.exe --include-ignored
    if ($LASTEXITCODE) { throw $cpu }
    Remove-Item $zip
  }
} finally {
  Pop-Location
  Remove-Item -LiteralPath $dir.FullName -Recurse -Force
}
```

## Validação desta prévia

Os 16 testes passaram sob Wine 10 com curl 8.24.0 e bsdtar 3.8.12 para Windows no prefixo descartável. Incluem as 256 combinações de CPU por variante, SHA-256, concorrência, recuperação de download parcial, nomes com espaço e acento, extração real, reutilização, adulteração e preservação de dados. P10 crítico, Clippy e ShellCheck passaram. O Dentes detectou 7/7 mutações na configuração AVX2. Os sete tamanhos do ícone conferem byte a byte. Duas compilações produziram os mesmos SHA-256.

- AVX2 · `5275f6e13816ec1bbf4b99ab4f8a4a195a5ff3f84ee19935185551fcbc3f9407`
- AVX512 · `ac63a8e61acf10d22434ebf36ebe4ec80eb0b92fd0d979a4cbdaa43520ce01fa`

O EXE AVX2 instalado pelo teste iniciou o Thorium e o perfil registrou 159.0.8154.74. A janela do navegador não permaneceu aberta no Wine. O EXE AVX512 exibiu erro na CPU AVX2 e saiu com código 1 antes do download. Falta validar a navegação em Windows nativo e o motor AVX-512 em hardware compatível. Em cada variante, abra uma página, confira versão e perfil em chrome://version e a sandbox em chrome://sandbox, feche e reabra sem rede. Confira que os dados persistiram e o navegador padrão não mudou.

Código e ícone adaptado sob GPL-3.0-only. Veja [créditos](../../logos/Rustion/NOTICE.txt) e [licença](../../logos/Rustion/GPL-3.0.txt).
