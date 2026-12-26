![Rustion](docs/rustion/brand/rustion.png)

<p align="center">
  <a href="https://github.com/Palluss/Rustion/releases"><strong>Downloads</strong></a> ·
  <a href="#windows">Windows</a> ·
  <a href="#linux">Linux</a> ·
  <a href="#personalização">Personalização</a> ·
  <a href="#código-e-licenças">Código e licenças</a>
</p>

**Rustion** é um fork do [Thorium de gz83](https://github.com/gz83/thorium) para quem quer experimentar o navegador com um perfil separado. O inicializador, escrito em Rust, verifica o processador antes de abrir o Thorium. No Linux com KDE, você também pode escolher as cinco cores do ícone do atalho.

A reescrita em Rust é gradual. Nesta prévia, o Thorium original continua responsável pelas páginas, pelo JavaScript e pela renderização com Chromium, Blink e V8.

## Qual versão baixar?

- **AVX2** é a escolha para processadores com AVX2, FMA e F16C, como o Ryzen 5 5600X usado nos testes.
- **AVX-512** exige também as extensões F, CD, VL, BW e DQ ativas. Se a máquina não oferecer todas elas, use AVX2.

As duas opções são para x86-64. A prévia AVX2 abriu uma página de teste no Linux com KDE Plasma. A AVX-512 passou nos testes de seleção de CPU e recusou a execução em uma máquina incompatível. Falta medir a navegação em hardware AVX-512.

## Windows

No Windows 11 x64, baixe o inicializador [AVX2](https://github.com/Palluss/Rustion/releases/download/v0.1.1-preview.1/Rustion-Preview-0.1.1-AVX2.exe) ou [AVX-512](https://github.com/Palluss/Rustion/releases/download/v0.1.1-preview.1/Rustion-Preview-0.1.1-AVX512.exe) e o [arquivo de verificação](https://github.com/Palluss/Rustion/releases/download/v0.1.1-preview.1/SHA256SUMS). Confira o SHA-256 do arquivo com o valor publicado em **SHA256SUMS**. No PowerShell, abra a pasta de downloads e execute:

```powershell
Get-FileHash -Algorithm SHA256 .\Rustion*.exe
```

**Primeira abertura no Windows.** Depois de conferir o SHA-256, abra o EXE pela lista de downloads do navegador (Ctrl+J). Assim você não depende do duplo clique no gerenciador de arquivos. Mantenha o SmartScreen ativo. Se o Windows bloquear o arquivo, interrompa a instalação.

**Para abrir de novo**, use o atalho da área de trabalho. Se ele não aparecer e a instalação já tiver terminado, pressione Win+R e informe o caminho da variante instalada.

- AVX2 — `%LOCALAPPDATA%\Rustion\Preview-159.0.8154.74-AVX2\Rustion.exe`
- AVX-512 — `%LOCALAPPDATA%\Rustion\Preview-159.0.8154.74-AVX512\Rustion.exe`

Na primeira abertura, ele baixa cerca de 381 MB do Thorium, confere o arquivo e cria um perfil separado. O instalador cria um atalho **Rustion AVX2** ou **Rustion AVX512** na área de trabalho. Após a instalação, você pode excluir o EXE de Downloads. Reserve 1,5 GB livres. O motor desta prévia é fixo e o Rustion não o atualiza automaticamente.

Os EXEs não têm assinatura digital. Consulte o [guia do Windows](rustion/windows/README.md) para ver as pastas usadas, os testes e a remoção.

## Linux

A prévia para Linux usa pacotes Debian x64, APT e KDialog.

Baixe [os dois pacotes .deb e o SHA256SUMS](rustion/README.md#instalar). Escolha a mesma variante nos dois pacotes. O APT identifica as duas variantes do Thorium pelo mesmo nome e número de versão.

Abra o terminal na pasta dos downloads. Para AVX-512, troque `AVX2` por `AVX512` na primeira linha.

```bash
cpu=AVX2
motor="thorium-browser_159.0.8154.74_${cpu}.deb"
app="rustion-preview_0.1.0-preview1_${cpu}_amd64.deb"
test -f "$motor" && test -f "$app" && sha256sum --ignore-missing -c SHA256SUMS &&
sudo apt install "./$motor" "./$app"
```

Abra **Rustion (Preview)** no menu do KDE. O perfil fica em `~/.config/rustion-preview`. Se você já tem o Thorium instalado, consulte o [guia de instalação, compilação e remoção](rustion/README.md) antes de trocar o motor.

## Personalização

![Ícones Rustion marrom, Thorium azul, Multicor e um exemplo personalizado em verde](docs/rustion/brand/palettes.png)

No KDE, clique com o botão direito no atalho e selecione **Personalizar ícone**. Escolha um dos três temas ou defina individualmente as cores do topo, da esquerda, da direita, do anel e do centro. A alteração vale para o atalho. O ícone da janela e os menus internos ainda pertencem ao Thorium.

Para experimentar as cores no navegador e salvar o SVG, baixe o [editor de ícones](docs/rustion/editor.html) e abra o arquivo localmente.

## Código e licenças

- [Inicializador em Rust para Linux](rustion/kubuntu.rs) e [testes](rustion/tests.rs)
- [Logotipo em SVG](logos/Rustion/rustion.svg) e [ícones para o aplicativo](logos/Rustion)
- [Código e documentação originais do Thorium M159](https://github.com/gz83/thorium/tree/M159.0.8154.74)

O inicializador e a arte adaptada usam [GPL-3.0-only](logos/Rustion/GPL-3.0.txt). O ícone deriva do trabalho de [Alexander Frick](logos/Rustion/NOTICE.txt). Os arquivos herdados mantêm as respectivas licenças, incluindo a [licença do Thorium](LICENSE.md).
