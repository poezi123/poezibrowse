#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd -P)"
prefix="${PREFIX:-$HOME/.local}"
app=io.github.poezi123.PoeziBrowse
case "$prefix" in
  /*) ;;
  *) echo 'PREFIX muss ein absoluter Pfad sein.' >&2; exit 1 ;;
esac
case "$prefix" in
  *'"'*|*'\'*|*'$'*|*'`'*|*$'\n'*|*$'\r'*) echo 'Ungeeigneter Pfad für einen Desktop-Eintrag.' >&2; exit 1 ;;
esac
"$here/usr/bin/poezibrowse" --version
install -d "$prefix/lib/poezibrowse" "$prefix/share/applications"
cp -R "$here/usr/lib/poezibrowse/." "$prefix/lib/poezibrowse/"
for folder in icons doc licenses; do
    install -d "$prefix/share/$folder"
    cp -R "$here/usr/share/$folder/." "$prefix/share/$folder/"
done
install -Dm755 "$here/usr/bin/poezibrowse" "$prefix/bin/poezibrowse"
entry="$prefix/share/applications/$app.desktop"
tmp="$(mktemp "$prefix/share/applications/.$app.XXXXXXXX")"
trap 'rm -f -- "$tmp"' EXIT
while IFS= read -r line || [[ -n "$line" ]]; do
    case "$line" in
        Exec=poezibrowse*) printf 'Exec="%s/bin/poezibrowse"%s\n' "${prefix//%/%%}" "${line#Exec=poezibrowse}" ;;
        *) printf '%s\n' "$line" ;;
    esac
done < "$here/usr/share/applications/$app.desktop" > "$tmp"
chmod 644 "$tmp"
mv -f -- "$tmp" "$entry"
if command -v update-desktop-database >/dev/null; then update-desktop-database "$prefix/share/applications" || true; fi
if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -q "$prefix/share/icons/hicolor" 2>/dev/null || true; fi
printf 'PoeziBrowse ist installiert. Starte %s/bin/poezibrowse\n' "$prefix"
