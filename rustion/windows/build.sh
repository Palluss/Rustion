#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-only
set -euo pipefail
if [[ $# != 1 || ! -d $1/lib/rustlib/x86_64-pc-windows-gnu ]]; then
    echo "Uso: $0 DIRETORIO_DO_SYSROOT (veja README.md)" >&2
    exit 64
fi
root=$(realpath "$1")
cd "$(dirname "$0")"
export PATH="${root}/usr/bin:${PATH}"
work=$(mktemp -d "${PWD}/.build.XXXXXX")
trap 'rm -rf -- "${work}"' EXIT
gcc=x86_64-w64-mingw32-gcc-posix
flags=(--edition 2021 -D warnings --sysroot "${root}" --target x86_64-pc-windows-gnu
       -C linker="${gcc}" -C target-feature=+crt-static -C "link-arg=-Wl,--no-insert-timestamp")
rustfmt --edition 2021 --check main.rs
mkdir -p ../../release
for cpu in AVX2 AVX512; do
    cfg=()
    define=()
    if [[ ${cpu} == AVX512 ]]; then
        cfg=(--cfg avx512)
        define=(-DAVX512)
    fi
    exe="Rustion-Preview-0.1.0-${cpu}.exe"
    x86_64-w64-mingw32-windres --preprocessor="${gcc}" --preprocessor-arg=-E \
        --preprocessor-arg=-xc "${define[@]}" rustion.rc -O coff -o "${work}/icon.o"
    clippy-driver "${flags[@]}" "${cfg[@]}" -W clippy::pedantic -W clippy::unwrap_used \
        --test main.rs -o "${work}/tests.exe"
    timeout 90 wine "${work}/tests.exe"
    rustc "${flags[@]}" "${cfg[@]}" -C opt-level=s -C lto -C panic=abort -C strip=symbols \
        -C link-arg="${work}/icon.o" main.rs -o "${work}/${exe}"
    objdump -p "${work}/${exe}" > "${work}/pe"
    grep -q 'pei-x86-64' "${work}/pe"
    grep -q 'Resource Directory' "${work}/pe"
    if grep -Ei 'DLL Name:.*(libgcc|libstdc|winpthread)' "${work}/pe"; then
        exit 1
    fi
    sha256sum "${work}/${exe}"
done
mv "${work}"/Rustion-*.exe ../../release/
