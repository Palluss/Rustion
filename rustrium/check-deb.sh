#!/bin/bash
# Budget: 60 lines for packaging, 60 for package verification.
set -euo pipefail
deb=$(realpath -e "${1:?provide the Rustrium .deb}")
engine=$(realpath -e "${2:?provide the extracted Thorium opt directory}")
test -x "$engine/chromium.org/thorium/thorium"
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
dpkg-deb -x "$deb" "$root"
test "$(dpkg-deb -f "$deb" Package)" = rustrium-preview
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
test "$(dpkg-deb -f "$deb" Depends)" = "thorium-browser (>= 159.0.8154.74-1), kdialog, libc6 (>= 2.39), libgcc-s1"
test -s "$root/usr/share/doc/rustrium-preview/copyright"
desktop="$root/usr/share/applications/rustrium.desktop"
desktop-file-validate "$desktop"
test -s "$root/usr/share/icons/hicolor/scalable/apps/rustrium.svg"
bin=/usr/lib/rustrium/rustrium
grep -Fxq "Exec=$bin" "$desktop"
test -x "$root$bin"
sandbox=(timeout 30 bwrap --ro-bind / / --dev-bind /dev /dev --proc /proc --tmpfs /tmp
  --ro-bind "$engine" /opt --overlay-src /usr/lib --overlay-src "$root/usr/lib" --ro-overlay /usr/lib
  --dir "/tmp/Prévia KDE" --setenv HOME "/tmp/Prévia KDE" --unsetenv XDG_DATA_HOME
  --unsetenv XDG_CONFIG_HOME --unsetenv XDG_CACHE_HOME)
mkdir -p "$root/usr/lib/rustrium/packages/m159" "$root/home"
ln -s "$engine" "$root/usr/lib/rustrium/packages/m159/opt"
HOME="$root/home" timeout 30 "$root$bin" --smoke-test > "$root/dom"
grep -Fq '<title>Rustrium M159</title>' "$root/dom"
"${sandbox[@]}" /bin/bash -ec '
    "$1" --install
    "$1" --colors "#123456" "#ffffff" "#000000" "#abcdef" "#987654"
    entry="$HOME/.local/share/applications/rustrium.desktop"
    desktop-file-validate "$entry"
    grep -Fq "$1" "$entry"
    before=$(sha256sum "$entry")
    if "$1" --colors "#xyzxyz" 2>/dev/null; then exit 1; fi
    test "$before" = "$(sha256sum "$entry")"
' bash "$bin"
echo "Package, desktop action and browser smoke test passed."
