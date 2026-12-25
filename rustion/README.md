# Rustion Preview 0.1.0 para Linux

O inicializador em Rust abre o Thorium com um perfil próprio em `~/.config/rustion-preview`. O menu de contexto do atalho no KDE permite escolher Rustion, Thorium, Multicor ou as cinco cores individuais. A personalização vale para o atalho. A janela, os menus internos e as páginas usam a identidade do motor original.

## Instalar

O pacote .deb requer Linux amd64 com APT, glibc 2.39 ou superior e KDialog. Escolha **um par** de arquivos na mesma variante. Os dois motores do Thorium usam o mesmo nome de pacote Debian e a mesma versão. O APT não distingue a variante da CPU.

- **AVX2** requer AVX2, FMA e F16C. Baixe [Rustion AVX2](https://github.com/Palluss/Rustion/releases/download/v0.1.0-preview.1/rustion-preview_0.1.0-preview1_AVX2_amd64.deb) e [Thorium AVX2](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/thorium-browser_159.0.8154.74_AVX2.deb).
- **AVX-512** requer também AVX512F, CD, VL, BW e DQ. Baixe [Rustion AVX-512](https://github.com/Palluss/Rustion/releases/download/v0.1.0-preview.1/rustion-preview_0.1.0-preview1_AVX512_amd64.deb) e [Thorium AVX-512](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/thorium-browser_159.0.8154.74_AVX512.deb).

Baixe [SHA256SUMS](https://github.com/Palluss/Rustion/releases/download/v0.1.0-preview.1/SHA256SUMS) na mesma pasta. Para a segunda opção, troque AVX2 por AVX512 na primeira linha. Em uma instalação nova, execute nesta pasta.

```bash
cpu=AVX2
motor="thorium-browser_159.0.8154.74_${cpu}.deb"
app="rustion-preview_0.1.0-preview1_${cpu}_amd64.deb"
test -f "$motor" && test -f "$app" && sha256sum --ignore-missing -c SHA256SUMS &&
sudo apt install "./$motor" "./$app"
```

Se já usa Thorium compatível, verifique a variante instalada antes de instalar apenas o Rustion. O motor vem de `/opt/chromium.org/thorium/thorium` e recebe atualizações separadamente. O inicializador Rust verifica as instruções da CPU antes de abrir o motor. A otimização por conjunto de instruções está no Thorium original. Este guia cobre os pacotes do Linux.

Abra **Rustion (Preview)** pelo menu do KDE. Para trocar o ícone, clique com o botão direito no atalho e escolha **Personalizar ícone**. Também é possível informar as cores na ordem topo, esquerda, direita, anel e centro.

```bash
/usr/lib/rustion/rustion --colors '#75402B' '#B76C43' '#E6AD79' '#321B13' '#A8522A'
```

Para desinstalar, use `sudo apt remove rustion-preview`. O perfil e as preferências pessoais permanecem. Se personalizou o ícone, remova também o atalho local `~/.local/share/applications/rustion.desktop`.

## Compilar e verificar

Na raiz do código da prévia, use Rust, dpkg-deb, desktop-file-validate e bubblewrap. Os testes usam pastas temporárias e o motor oficial extraído.

```bash
set -e
tmp=$(mktemp -d)
rustc --edition 2021 --test -D warnings rustion/kubuntu.rs -o "$tmp/tests"
"$tmp/tests"
./rustion/build-deb.sh AVX2
dpkg-deb -x thorium-browser_159.0.8154.74_AVX2.deb "$tmp/engine"
./rustion/check-deb.sh release/rustion-preview_0.1.0-preview1_AVX2_amd64.deb "$tmp/engine/opt"
```

Para testar AVX-512, troque AVX2 por AVX512 e acrescente `--cfg avx512` ao rustc. Em uma CPU incompatível, o teste confirma a recusa e pula a renderização.

O teste do KDE valida o arquivo desktop em um sistema de arquivos isolado. A renderização de uma página HTML ocorre em modo headless usando o executável extraído do pacote e um perfil descartável. Não é um teste de interação visual com o Plasma.

O código do inicializador e a arte adaptada usam GPL-3.0-only. Consulte [os créditos](../logos/Rustion/NOTICE.txt) e [a licença](../logos/Rustion/GPL-3.0.txt).
