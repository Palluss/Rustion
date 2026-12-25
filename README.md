![Rustion • Windows e Kubuntu x64](docs/rustion/brand/cover.png)

<p align="center">
  <a href="https://github.com/FutureBilionare/Rustion/releases"><strong>Downloads</strong></a> ·
  <a href="#windows">Windows</a> ·
  <a href="#kubuntu">Kubuntu</a> ·
  <a href="#personalização">Personalização</a> ·
  <a href="#código-e-licenças">Código e licenças</a>
</p>

**Rustion** é um fork do [Thorium M159 de gz83](https://github.com/gz83/thorium/releases/tag/M159.0.8154.74) para quem quer experimentar o navegador com um perfil separado. O inicializador, escrito em Rust, verifica o processador antes de abrir o Thorium. No Kubuntu, você também pode escolher as cinco cores do ícone do atalho.

A reescrita em Rust é gradual. Nesta prévia, o Thorium original continua responsável pelas páginas, pelo JavaScript e pela renderização com Chromium, Blink e V8.

## Qual versão baixar?

- **AVX2** é a escolha para processadores com AVX2, FMA e F16C, como o Ryzen 5 5600X usado nos testes.
- **AVX-512** exige também as extensões F, CD, VL, BW e DQ ativas. Se a máquina não oferecer todas elas, use AVX2.

As duas opções são para x86-64. A prévia AVX2 abriu uma página de teste no Kubuntu 26.04. A AVX-512 passou nos testes de seleção de CPU e recusou a execução em uma máquina incompatível. Falta medir a navegação em hardware AVX-512.

## Windows

Na [página de versões](https://github.com/FutureBilionare/Rustion/releases), procure o arquivo **.exe** correspondente ao seu processador. Confira o SHA-256 do arquivo com o valor publicado em **SHA256SUMS**. No PowerShell, abra a pasta de downloads e execute:

```powershell
Get-FileHash -Algorithm SHA256 .\Rustion*.exe
```

Quando os valores coincidirem, abra o executável. A primeira versão para Windows está em preparação. Os arquivos de código-fonte do GitHub não são instaladores.

## Kubuntu

Baixe o **.deb do Rustion**, o **.deb do Thorium M159** e o arquivo **SHA256SUMS**. Escolha a mesma variante nos dois pacotes. O APT identifica as duas variantes do Thorium pelo mesmo nome e número de versão.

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

- [Inicializador em Rust para Kubuntu](rustion/kubuntu.rs) e [testes](rustion/tests.rs)
- [Logotipo em SVG](logos/Rustion/rustion.svg) e [ícones para o aplicativo](logos/Rustion)
- [Código e documentação originais do Thorium M159](https://github.com/gz83/thorium/tree/M159.0.8154.74)

O inicializador e a arte adaptada usam [GPL-3.0-only](logos/Rustion/GPL-3.0.txt). O ícone deriva do trabalho de [Alexander Frick](logos/Rustion/NOTICE.txt). Os arquivos herdados mantêm as respectivas licenças, incluindo a [licença do Thorium](LICENSE.md).
