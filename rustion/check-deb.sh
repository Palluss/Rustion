#!/bin/bash
# Budget: 60 lines for packaging, 60 for package verification.
set -euo pipefail
deb=$(realpath -e "${1:?provide the Rustion .deb}")
engine=$(realpath -e "${2:?provide the extracted Thorium opt directory}")
test -x "$engine/chromium.org/thorium/thorium"
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
dpkg-deb -x "$deb" "$root"
test "$(dpkg-deb -f "$deb" Package)" = rustion-preview
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
test "$(dpkg-deb -f "$deb" Depends)" = "thorium-browser (>= 159.0.8154.74-1), kdialog, libc6 (>= 2.39), libgcc-s1"
test -s "$root/usr/share/doc/rustion-preview/copyright"
desktop="$root/usr/share/applications/rustion.desktop"
desktop-file-validate "$desktop"
test -s "$root/usr/share/icons/hicolor/scalable/apps/rustion.svg"
bin=/usr/lib/rustion/rustion
grep -Fxq "Exec=$bin" "$desktop"
test -x "$root$bin"
sandbox=(timeout 30 bwrap --ro-bind / / --dev-bind /dev /dev --proc /proc --tmpfs /tmp
  --ro-bind "$engine" /opt --overlay-src /usr/lib --overlay-src "$root/usr/lib" --ro-overlay /usr/lib
  --dir "/tmp/Prévia KDE" --setenv HOME "/tmp/Prévia KDE" --unsetenv XDG_DATA_HOME
  --unsetenv XDG_CONFIG_HOME --unsetenv XDG_CACHE_HOME)
case "$(dpkg-deb -f "$deb" Version)" in
    *+avx512) folder=m159-avx512 ;;
    *+avx2) folder=m159 ;;
    *) exit 2 ;;
esac
mkdir -p "$root/usr/lib/rustion/packages/$folder" "$root/home"
ln -s "$engine" "$root/usr/lib/rustion/packages/$folder/opt"
if HOME="$root/home" timeout 30 "$root$bin" --smoke-test > "$root/dom" 2>"$root/log"; then
    grep -Fq '<title>Rustion M159</title>' "$root/dom"
    echo "Browser smoke test passed."
elif [[ $folder = m159-avx512 ]] && grep -q 'Rustion requer AVX-512' "$root/log"; then
    echo "AVX-512 unsupported, rejection verified. Browser test skipped."
else
    cat "$root/log" >&2
    exit 1
fi
"${sandbox[@]}" /bin/bash -ec '
    "$1" --install
    "$1" --colors "#123456" "#ffffff" "#000000" "#abcdef" "#987654"
    entry="$HOME/.local/share/applications/rustion.desktop"
    desktop-file-validate "$entry"
    grep -Fq "$1" "$entry"
    before=$(sha256sum "$entry")
    if "$1" --colors "#xyzxyz" 2>/dev/null; then exit 1; fi
    test "$before" = "$(sha256sum "$entry")"
' bash "$bin"
echo "Package and desktop action passed."
