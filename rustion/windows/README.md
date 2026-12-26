# Rustion Preview 0.1.1 para Windows x64

Escolha **um** inicializador. Abra o EXE baixado com dois cliques como usuário comum. Após a instalação, use o atalho **Rustion AVX2** ou **Rustion AVX512** na área de trabalho. Pode apagar a cópia de Downloads. No primeiro uso, aguarde a janela de progresso. Reserve 1,5 GB livres e conexão com o GitHub. Use Windows 11 x64 atualizado com curl.exe e tar.exe do sistema. Os EXEs desta prévia não têm assinatura Authenticode.

- `Rustion-Preview-0.1.1-AVX2.exe` requer AVX2, FMA e F16C.
- `Rustion-Preview-0.1.1-AVX512.exe` requer também AVX512F, CD, VL, BW e DQ.

A otimização está no motor. O inicializador roda em x64 básico e verifica as instruções disponíveis antes de criar pastas ou baixar arquivos. O ícone Rustion aparece no EXE. A janela, a barra de tarefas e as páginas internas podem mostrar Thorium.

## O que fica no computador

Cada variante usa `%LOCALAPPDATA%\Rustion\Preview-159.0.8154.74-AVX2` ou a pasta equivalente terminada em `AVX512`. O inicializador fica nessa pasta com o nome `Rustion.exe`. O atalho aponta para ele. O perfil fica em `Profile` e o motor em `Engine`. Não há instalação global, associação de arquivos, migração de perfil ou troca de navegador padrão. O programa ignora argumentos externos.

O download de 381 MB vem da [release beta M159.0.8154.74 de gz83/thorium](https://github.com/gz83/thorium/releases/tag/M159.0.8154.74). A versão é fixa e não há atualização automática pelo Rustion. Antes de distribuir, avalie se a versão ainda atende aos requisitos de segurança. Para outra versão, confira novamente os ativos e use uma pasta nova.

- [ZIP AVX2](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/Thorium_AVX2_159.0.8154.74.zip) · 381008144 bytes · `939351347d9833abd79dfd21f2a299a3367960f97dbde5921af0a60209e49750`
- [ZIP AVX512](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/Thorium_AVX512_159.0.8154.74.zip) · 380894420 bytes · `ca984eb5d1354ce01aa4d9dae2273e7f321962efe2bd84d13fac359fe3f8d69a`

Os tamanhos e SHA-256 acima vêm da [API oficial da release](https://api.github.com/repos/gz83/thorium/releases/tags/M159.0.8154.74), nos campos size e digest. O inicializador exige HTTPS e verifica o ZIP com BCrypt antes de extrair somente BIN. Verifica também os hashes de thorium.exe e chrome.dll extraídos dos ZIPs validados, inclusive nas aberturas seguintes, sem baixar de novo. Os demais arquivos recebem a verificação do ZIP no primeiro uso. O diretório local deve ser confiável e privado.

A instalação usa trava por variante e renomeia a pasta após a conferência. O programa chama BIN\thorium.exe diretamente com perfil próprio e mantém as opções padrão de sandbox e criptografia. Os BATs portáteis originais desativam a criptografia e o vínculo com a máquina e ficam fora da instalação.

Se a conexão cair, abra novamente. Se a instalação estiver ocupada, aguarde a primeira janela. Se o motor existente falhar na conferência, feche o navegador e renomeie apenas `Engine` para `Engine.old` antes de reabrir. Preserve `Profile`. Para restaurar o atalho, execute de novo o arquivo baixado da mesma variante. Para desinstalar, remova o atalho, o Rustion.exe instalado e a pasta Engine. Apagar o perfil elimina dados pessoais.

## Compilação e testes no Windows

Com Rust estável para x64 MSVC, Windows SDK e PowerShell 7, execute `./rustion/windows/build.ps1` na raiz do repositório. Os executáveis ficam em `release`. O fluxo Rustion Windows do GitHub Actions usa uma máquina descartável para testar instalação e reabertura pelo atalho AVX2 após excluir a cópia baixada. A variante AVX-512 ainda precisa de validação em hardware compatível.

A instalação chama o Windows PowerShell e o WScript.Shell para criar o atalho no diretório de área de trabalho identificado pelo Windows. Caso uma política local bloqueie o atalho, use o Rustion.exe instalado.

Para compilar em Linux com um sysroot GNU para Windows x64 e MinGW, use `./rustion/windows/build.sh CAMINHO_DO_SYSROOT`. Essa compilação verifica os binários sem executá-los.

## Validação adicional com os dois arquivos oficiais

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

Código e ícone adaptado sob GPL-3.0-only. Veja [créditos](../../logos/Rustion/NOTICE.txt) e [licença](../../logos/Rustion/GPL-3.0.txt).
