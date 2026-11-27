#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
stage="${TMPDIR:-/var/tmp}/poezibrowse-build"
copy="$stage/poezibrowse"

rm -rf -- "$copy"
mkdir -p "$copy"
(cd "$root" && git ls-files -z | tar --null -T - -cf -) | tar -C "$copy" -xf -
(cd "$copy/packaging/arch" && makepkg -f --noconfirm)
cp "$copy"/packaging/arch/poezibrowse-*.pkg.tar.zst "$root/packaging/arch/"
echo "Paket liegt in $root/packaging/arch"
