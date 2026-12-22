#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd -P)"
prefix="${PREFIX:-$HOME/.local}"
[[ "$prefix" = /* ]] || { echo 'PREFIX muss ein absoluter Pfad sein.' >&2; exit 1; }
cd "$here/usr"
while IFS= read -r -d '' item; do
    rm -f -- "$prefix/$item"
done < <(find bin/poezibrowse lib/poezibrowse share/doc/poezibrowse share/licenses/poezibrowse share/applications/io.github.poezi123.PoeziBrowse.desktop share/icons/hicolor/scalable/apps/io.github.poezi123.PoeziBrowse.svg -type f -print0)
for folder in lib/poezibrowse/locales lib/poezibrowse share/doc/poezibrowse share/licenses/poezibrowse; do
    rmdir -- "$prefix/$folder" 2>/dev/null || true
done
if command -v update-desktop-database >/dev/null; then update-desktop-database "$prefix/share/applications" || true; fi
if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q "$prefix/share/icons/hicolor" 2>/dev/null || true; fi
echo 'PoeziBrowse wurde entfernt. Deine persönlichen Browserdaten bleiben erhalten.'
