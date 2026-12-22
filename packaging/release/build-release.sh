#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/../.." && pwd)"
target="${1:?Zielordner fehlt – packaging/release/build-release.sh <zielordner>}"
version="$(sed -nE 's/^version = "([0-9.]+)"/\1/p' "$root/Cargo.toml" | head -1)"
appid=io.github.poezi123.PoeziBrowse
binary="$root/target/release/poezibrowse"

(cd "$root" && cargo build --release --locked --features cef)

cefdir="${CEF_PATH:-$(find "$root/target/release/build" -type d -name cef_linux_x86_64 -print -quit)}"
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
  install -Dm644 "$cefdir/libcef.so" "$libdir/libcef.so"
  strip --strip-unneeded "$libdir/libcef.so" 2>/dev/null || true
  install -Dm644 "$cefdir/libvk_swiftshader.so" "$libdir/libvk_swiftshader.so" 2>/dev/null || true
  strip --strip-unneeded "$libdir/libvk_swiftshader.so" 2>/dev/null || true
  for f in libvulkan.so.1 libEGL.so libGLESv2.so icudtl.dat v8_context_snapshot.bin snapshot_blob.bin chrome_100_percent.pak chrome_200_percent.pak resources.pak vk_swiftshader_icd.json; do
    [[ -f "$cefdir/$f" ]] && install -Dm644 "$cefdir/$f" "$libdir/$f"
  done
  install -d "$libdir/locales"
  cp -a "$cefdir/locales/." "$libdir/locales/" 2>/dev/null || true
}

stage() {
  local dest="$1"
  install -Dm755 "$binary" "$dest/usr/bin/poezibrowse"
  install -Dm644 "$root/packaging/linux/$appid.desktop" "$dest/usr/share/applications/$appid.desktop"
  install -Dm644 "$root/packaging/linux/$appid.svg" "$dest/usr/share/icons/hicolor/scalable/apps/$appid.svg"
  install -Dm644 "$cefdir/LICENSE.txt" "$dest/usr/share/licenses/poezibrowse/CEF-LICENSE.txt"
  install -Dm644 "$cefdir/CREDITS.html" -t "$dest/usr/share/licenses/poezibrowse"
  install -Dm755 "$work/lyrebird/lyrebird" "$dest/usr/lib/poezibrowse/lyrebird"
  install -Dm644 "$root/LICENSE" "$work/lyrebird/LICENSE.lyrebird" -t "$dest/usr/share/licenses/poezibrowse"
  local doc="$dest/usr/share/doc/poezibrowse"
  install -Dm644 "$root/README.de.md" -t "$doc"
  tar -C "$root" --exclude='*/__pycache__' --exclude='packaging/arch/src' --exclude='packaging/arch/pkg' \
      --exclude='*.pkg.tar.*' --exclude='tor-expert-bundle-*.tar.gz' --exclude='*.log' \
      -czf "$doc/Quellcode.tar.gz" Cargo.toml Cargo.lock build.rs LICENSE README.md README.de.md CHANGELOG.md \
      src tests assets docs packaging
  stage_cef "$dest"
}

deb="$work/deb"
stage "$deb"
tarroot="$work/poezibrowse-$version-linux-x64"
mkdir -p "$tarroot"
cp -a "$deb/usr" "$tarroot/"
gzip -n -9 -c "$root/CHANGELOG.md" > "$deb/usr/share/doc/poezibrowse/changelog.gz"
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
Depends: libc6 (>= 2.39), libgcc-s1, libwebkit2gtk-4.1-0 (>= 2.40), libjavascriptcoregtk-4.1-0 (>= 2.40), libgtk-3-0t64, libsqlite3-0, libglib2.0-0t64, libgdk-pixbuf-2.0-0, libpango-1.0-0, libcairo2, libsoup-3.0-0, libvte-2.91-0, glib-networking, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, gstreamer1.0-libav, libnss3, libnspr4, libcups2t64, libdrm2, libgbm1, libasound2t64, libxkbcommon0, libx11-6, libxcomposite1, libxdamage1, libxrandr2, libxext6, libxfixes3, libatk1.0-0t64, libatk-bridge2.0-0t64, libatspi2.0-0t64, libxcb1, libxkbfile1, libudev1, libexpat1, libdbus-1-3, hicolor-icon-theme, librsvg2-common, bubblewrap, xdg-dbus-proxy, util-linux
Recommends: gstreamer1.0-plugins-bad, libsecret-tools
Suggests: tor, keepassxc, systemd, gh
Section: web
Priority: optional
Homepage: https://github.com/poezi123/poezibrowse
Description: Schlanker Webbrowser für Linux, geschrieben in Rust
 PoeziBrowse spart Arbeitsspeicher mit schlafenden Tabs, geteilten Prozessen
 und einem eingebauten Werbe- und Trackerblocker. Mit privaten Tabs, Tor-Tabs
 und KeePassXC-Anbindung.
CONTROL
(cd "$deb" && find usr -type f -print0 | LC_ALL=C sort -z | xargs -0 md5sum > DEBIAN/md5sums)
dpkg-deb --root-owner-group -Zzstd -z12 --threads-max=3 --build "$deb" "$target/poezibrowse_${version}_amd64.deb" >/dev/null

install -Dm644 "$root/packaging/release/README.md" "$tarroot/README.md"
install -Dm644 "$root/LICENSE" "$tarroot/LICENSE"
install -Dm644 "$work/lyrebird/LICENSE.lyrebird" "$tarroot/LICENSE.lyrebird"
install -Dm755 "$root/packaging/release/install.sh" "$tarroot/install.sh"
install -Dm755 "$root/packaging/release/uninstall.sh" "$tarroot/uninstall.sh"
tar -C "$work" --sort=name --owner=0 --group=0 --numeric-owner -cf - "poezibrowse-$version-linux-x64" | gzip -n -6 > "$target/poezibrowse-$version-linux-x64.tar.gz"

assets=("poezibrowse_${version}_amd64.deb" "poezibrowse-$version-linux-x64.tar.gz")
for pkg in "$root"/packaging/arch/poezibrowse-"$version"-*.pkg.tar.zst; do
  [[ -f "$pkg" ]] || continue
  [[ "$pkg" -ef "$target/${pkg##*/}" ]] || cp "$pkg" "$target/"
  assets+=("${pkg##*/}")
done
(cd "$target" && sha256sum "${assets[@]}" > SHA256SUMS.txt)
echo "Fertig: $target"
ls -la "$target"
