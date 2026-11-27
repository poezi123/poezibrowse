#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
target="${1:?Zielordner fehlt – packaging/release/build-release.sh <zielordner>}"
version="$(sed -nE 's/^version = "([0-9.]+)"/\1/p' "$root/Cargo.toml" | head -1)"
appid=io.github.poezi123.PoeziBrowse
dist="$root/target/dist"
binary="$dist/release/poezibrowse"
remap="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$root=/src"
prefixmap="-ffile-prefix-map=${CARGO_HOME:-$HOME/.cargo}=/cargo -ffile-prefix-map=$root=/src"

(cd "$root" && CARGO_TARGET_DIR="$dist" RUSTFLAGS="$remap" CFLAGS="$prefixmap" CXXFLAGS="$prefixmap" cargo build --release --locked --features cef)

cefdir="$(find "$dist/release/build" -maxdepth 3 -type d -name cef_linux_x86_64 | head -1)"
if [[ -z "$cefdir" || ! -f "$cefdir/libcef.so" ]]; then
  echo "CEF-Distribution nicht gefunden – erst 'cargo build --release --features cef' laufen lassen" >&2
  exit 1
fi

mkdir -p "$target"
target="$(cd "$target" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
"$root/packaging/tor/fetch-lyrebird.sh" "$work/lyrebird"

stage_cef() {
  local libdir="$1/usr/lib/poezibrowse"
  install -Dm755 "$cefdir/libcef.so" "$libdir/libcef.so"
  strip --strip-unneeded "$libdir/libcef.so" 2>/dev/null || true
  install -Dm755 "$cefdir/libvk_swiftshader.so" "$libdir/libvk_swiftshader.so" 2>/dev/null || true
  strip --strip-unneeded "$libdir/libvk_swiftshader.so" 2>/dev/null || true
  install -Dm4755 "$cefdir/chrome-sandbox" "$libdir/chrome-sandbox" 2>/dev/null || true
  for f in icudtl.dat v8_context_snapshot.bin snapshot_blob.bin chrome_100_percent.pak chrome_200_percent.pak resources.pak vk_swiftshader_icd.json; do
    [[ -f "$cefdir/$f" ]] && install -Dm644 "$cefdir/$f" "$libdir/$f"
  done
  install -d "$libdir/locales"
  cp -a "$cefdir/locales/." "$libdir/locales/" 2>/dev/null || true
}

stage() {
  local dest="$1"
  install -Dm755 "$binary" "$dest/usr/bin/poezibrowse"
  install -Dm644 "$root/packaging/linux/$appid.desktop" "$dest/usr/share/applications/$appid.desktop"
  for size in 16 24 32 48 64 128 256 512; do
    install -Dm644 "$root/packaging/linux/icons/$size.png" "$dest/usr/share/icons/hicolor/${size}x${size}/apps/$appid.png"
  done
  install -Dm644 "$root/packaging/linux/icon.svg" "$dest/usr/share/icons/hicolor/scalable/apps/$appid.svg"
  install -Dm755 "$work/lyrebird/lyrebird" "$dest/usr/lib/poezibrowse/lyrebird"
  stage_cef "$dest"
}

deb="$work/deb"
stage "$deb"
install -Dm644 "$root/LICENSE" "$deb/usr/share/doc/poezibrowse/copyright"
install -Dm644 "$work/lyrebird/LICENSE.lyrebird" "$deb/usr/share/doc/poezibrowse/LICENSE.lyrebird"
find "$deb" -type d -exec chmod 755 {} +
install -d "$deb/DEBIAN"
cat > "$deb/DEBIAN/control" <<CONTROL
Package: poezibrowse
Version: $version
Architecture: amd64
Maintainer: poezi123 <poezi123@users.noreply.github.com>
Installed-Size: $(du -sk --exclude=DEBIAN "$deb" | cut -f1)
Depends: libc6 (>= 2.39), libwebkit2gtk-4.1-0 (>= 2.40), libgtk-3-0t64 | libgtk-3-0, libsqlite3-0, libglib2.0-0t64 | libglib2.0-0, glib-networking, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, gstreamer1.0-libav, libvte-2.91-0, libnss3, libnspr4, libcups2 | libcups2t64, libdrm2, libgbm1, libasound2 | libasound2t64, libxkbcommon0, libxcomposite1, libxdamage1, libxrandr2, libxfixes3, libatspi2.0-0 | libatspi2.0-0t64, libxcb1, libxkbfile1
Recommends: bubblewrap, xdg-dbus-proxy, gstreamer1.0-plugins-bad, tor
Suggests: tor, keepassxc
Section: web
Priority: optional
Homepage: https://github.com/poezi123/poezibrowse
Description: Schlanker Webbrowser für Linux, geschrieben in Rust
 PoeziBrowse spart Arbeitsspeicher mit schlafenden Tabs, geteilten Prozessen
 und einem eingebauten Werbe- und Trackerblocker. Mit privaten Tabs, Tor-Tabs
 und KeePassXC-Anbindung.
CONTROL
dpkg-deb --root-owner-group --build "$deb" "$target/poezibrowse_${version}_amd64.deb" >/dev/null

tarroot="$work/poezibrowse-$version-linux-x64"
stage "$tarroot"
install -Dm644 "$root/LICENSE" "$tarroot/LICENSE"
install -Dm644 "$work/lyrebird/LICENSE.lyrebird" "$tarroot/LICENSE.lyrebird"
install -Dm755 "$root/packaging/release/install.sh" "$tarroot/install.sh"
install -Dm755 "$root/packaging/release/uninstall.sh" "$tarroot/uninstall.sh"
tar -C "$work" --owner=0 --group=0 -czf "$target/poezibrowse-$version-linux-x64.tar.gz" "poezibrowse-$version-linux-x64"

for pkg in "$root"/packaging/arch/poezibrowse-"$version"-*.pkg.tar.zst; do
  [[ -f "$pkg" ]] && cp "$pkg" "$target/"
done

(cd "$target" && sha256sum poezibrowse* > SHA256SUMS.txt)
echo "Fertig: $target"
ls -la "$target"
