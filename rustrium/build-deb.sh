#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
umask 022
cd "$(dirname "$0")/.."
test "$(dpkg --print-architecture)" = amd64
root=$(mktemp -d)
trap 'rm -rf -- "$root"' EXIT
bin="$root/usr/lib/rustrium/rustrium"
doc="$root/usr/share/doc/rustrium-preview"
install -Dm644 rustrium/debian/control "$root/DEBIAN/control"
install -Dm644 rustrium/debian/rustrium.desktop "$root/usr/share/applications/rustrium.desktop"
install -Dm644 logos/Rustrium/rustrium.svg "$root/usr/share/icons/hicolor/scalable/apps/rustrium.svg"
install -Dm644 logos/Rustrium/NOTICE.txt "$doc/copyright"
printf '\nLauncher: FutureBilionare, 2026. GPL-3.0-only.\n' >> "$doc/copyright"
cat logos/Rustrium/GPL-3.0.txt >> "$doc/copyright"
install -Dm644 rustrium/README.md "$doc/README.md"
mkdir -p "$(dirname "$bin")" release
rustc --edition 2021 -D warnings -O -C strip=symbols -C lto=fat -C codegen-units=1 rustrium/kubuntu.rs -o "$bin"
chmod 755 "$root"
export SOURCE_DATE_EPOCH=1798156800
dpkg-deb --root-owner-group -Zxz --build "$root" release/rustrium-preview_0.1.0-preview1_amd64.deb
