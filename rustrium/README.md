# Rustrium Preview 0.1.0 para Kubuntu

O inicializador em Rust abre o Thorium com um perfil próprio em `~/.config/rustrium-preview`. O menu de contexto do atalho no KDE permite escolher Rustrium, Thorium, Multicor ou as cinco cores individuais. A personalização vale para o atalho. A janela, os menus internos e as páginas usam a identidade do motor original.

## Instalar

Esta prévia foi desenvolvida para Kubuntu 26.04 amd64 com AVX2. O pacote depende do Thorium. Baixe o [motor AVX2 M159](https://github.com/gz83/thorium/releases/download/M159.0.8154.74/thorium-browser_159.0.8154.74_AVX2.deb), o pacote Rustrium e SHA256SUMS da prévia na mesma pasta. Confira as duas somas antes de instalar.

```bash
sha256sum -c SHA256SUMS &&
sudo apt install ./thorium-browser_159.0.8154.74_AVX2.deb ./rustrium-preview_0.1.0-preview1_amd64.deb
```

Se já tiver uma versão compatível mais recente do Thorium, mantenha-a e instale apenas o pacote Rustrium. O inicializador usa o motor instalado em `/opt/chromium.org/thorium/thorium`. As atualizações do motor são independentes. Esta prévia não inclui Chromium recompilado, Windows nem uma compilação especial para AVX-512.

Abra **Rustrium (Preview)** pelo menu do KDE. Para trocar o ícone, clique com o botão direito no atalho e escolha **Personalizar ícone**. Também é possível informar as cores na ordem topo, esquerda, direita, anel e centro.

```bash
/usr/lib/rustrium/rustrium --colors '#75402B' '#B76C43' '#E6AD79' '#321B13' '#A8522A'
```

Para desinstalar, use `sudo apt remove rustrium-preview`. O perfil e as preferências pessoais permanecem. Se personalizou o ícone, remova também o atalho local `~/.local/share/applications/rustrium.desktop`.

## Compilar e verificar

Na raiz do código da prévia, use Rust, dpkg-deb, desktop-file-validate e bubblewrap. Os testes usam pastas temporárias e o motor oficial extraído.

```bash
set -e
tmp=$(mktemp -d)
rustc --edition 2021 --test -D warnings rustrium/kubuntu.rs -o "$tmp/tests"
"$tmp/tests"
./rustrium/build-deb.sh
dpkg-deb -x thorium-browser_159.0.8154.74_AVX2.deb "$tmp/engine"
./rustrium/check-deb.sh release/rustrium-preview_0.1.0-preview1_amd64.deb "$tmp/engine/opt"
```

O teste do KDE valida o arquivo desktop em um sistema de arquivos isolado. A renderização de uma página HTML ocorre em modo headless usando o executável extraído do pacote e um perfil descartável. Não é um teste de interação visual com o Plasma.

O código do inicializador e a arte adaptada usam GPL-3.0-only. Consulte [os créditos](../logos/Rustrium/NOTICE.txt) e [a licença](../logos/Rustrium/GPL-3.0.txt).
