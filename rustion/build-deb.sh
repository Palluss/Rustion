#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
umask 022
cd "$(dirname "$0")/.."
test "$(dpkg --print-architecture)" = amd64
variant=${1:-AVX2}
case "$variant" in
    AVX2) flags=() ;;
    AVX512) flags=(--cfg avx512) ;;
    *) echo 'Use AVX2 ou AVX512' >&2; exit 2 ;;
esac
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
bin="$root/usr/lib/rustion/rustion"
doc="$root/usr/share/doc/rustion-preview"
install -Dm644 rustion/debian/control "$root/DEBIAN/control"
sed -i "s/~preview1$/~preview1+${variant,,}/;s/AVX2-capable/$variant-capable/" "$root/DEBIAN/control"
install -Dm644 rustion/debian/rustion.desktop "$root/usr/share/applications/rustion.desktop"
install -Dm644 logos/Rustion/rustion.svg "$root/usr/share/icons/hicolor/scalable/apps/rustion.svg"
install -Dm644 logos/Rustion/NOTICE.txt "$doc/copyright"
printf '\nLauncher: FutureBilionare, 2026. GPL-3.0-only.\n' >> "$doc/copyright"
cat logos/Rustion/GPL-3.0.txt >> "$doc/copyright"
install -Dm644 rustion/README.md "$doc/README.md"
mkdir -p "$(dirname "$bin")" release
rustc "${flags[@]}" --edition 2021 -D warnings -O -C strip=symbols -C lto=fat -C codegen-units=1 rustion/kubuntu.rs -o "$bin"
chmod 755 "$root"
export SOURCE_DATE_EPOCH=1798156800
dpkg-deb --root-owner-group -Zxz --build "$root" "release/rustion-preview_0.1.0-preview1_${variant}_amd64.deb"
