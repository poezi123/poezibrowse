<p align="center"><img src="packaging/linux/io.github.poezi123.PoeziBrowse.svg" width="64" alt="PoeziBrowse"></p>

## PoeziBrowse 0.10.4 for Linux x86_64

Install the local x86_64 build with `sudo pacman -U ./poezibrowse-0.10.4-1-x86_64.pkg.tar.zst`. Run `poezibrowse`. It reuses the regular PoeziBrowse XDG profile. The test build keeps its separate profile. To build this checkout, run `makepkg -si` in `packaging/arch`.

Select a preview in **Einstellungen → Design** and click **Speichern**. All five layouts share the favorites and sidebar controls. B · Glas remains the default. Choose a palette under **Farben** or set the accent, toolbar and start page colors separately. A custom wallpaper takes precedence.

WebKit is the default. The optional Chromium engine uses a separate profile and requests the Linux sandbox. A failed prerequisite check selects WebKit. The key button fills saved logins in both engines using the same vault, unlock policy and verified HTTPS. Chromium requires a visible main-document password field with a same-origin form target and closed developer tools. Save or update logins explicitly using the browser dialog. Chromium does not collect submitted passwords. New profiles prompt each time. The seven-day option requires TPM 2.0 and user-scoped systemd credentials. Re-enter your master password after upgrading. The KDBX stays in place. Install keepassxc to save entries.

Tor tabs use ephemeral WebKit storage, separate bookmarks and no password manager. They require a ready Tor process and reject local destinations. For local checks see `tests/navigation_smoke.py`, `tests/tor_offline.py` and `tests/interaction_bench.py`.

### GitHub releases in 0.10.4

In a normal tab, open a GitHub repository’s Releases page and select **Release-Upload**. This optional route uses the GitHub CLI (Arch package `github-cli`, Debian package `gh`). Run `gh auth login --hostname github.com --web` once. The CLI account may differ from your browser account. Choose the files, enter an existing Git tag and confirm the repository and file list. Up to 32 regular files with simple package names can go into a new or existing draft. The browser verifies sizes and SHA-256 digests and never overwrites assets. Review the draft, title and release notes on GitHub and publish it yourself. Unsaved fields in the website editor do not transfer. The WebKit website uploader may still fail. Chromium also has a native file picker for the GitHub release form.

### Uploads

In normal and private WebKit tabs, drop local files onto a web upload area and confirm the destination and file list. This works on HTTPS and loopback pages in the main document. Switching tabs or navigating away cancels the prompt. Up to 64 regular files can be dropped together. Directories, embedded frames and Tor tabs are excluded. Sites may impose additional restrictions. Their normal file chooser remains available.

To run the regression tests on an isolated X display with GTK 3, PyGObject, Python 3.11+ and xdotool, use `python3 tests/file_drop.py target/release/poezibrowse`. Add `--large` for three generated package-sized files. The test only sends files to its local HTTP server.

### Changes in 0.10.2

In a normal or private tab, typing `0.0.0.0:8030` opens `http://127.0.0.1:8030`. Use HTTP for a local HTTP server. Explicit HTTPS stays HTTPS. The equivalent IPv6 shortcut is `[::]:8030`. Tor tabs continue to reject local addresses. Blocked subframes no longer send the entire Tor tab back to the start page.

The RAM estimate is visible in all five layouts. Closing a tab mutes its audio and unloads the page. Website permission prompts now default to a one-time decision. Saved grants are scoped to the scheme, host and port. Previous host-only grants require fresh confirmation.

On Garuda and Arch, notices for WebKitGTK updates use the local Pacman package database. PoeziBrowse never performs a system update. On Debian 13, Ubuntu 24.04 or Linux Mint 22, use `sudo apt install ./poezibrowse_0.10.4_amd64.deb`. For the generic archive, see [the installation instructions](packaging/release/README.md).

---

## Previous release documentation for PoeziBrowse 0.9.2

<p align="center">
  <img src="docs/icon.png" width="128" alt="PoeziBrowse logo">
</p>

<h1 align="center">PoeziBrowse</h1>

<p align="center">
  <b>A lean web browser for Linux, written in Rust.</b><br>
  Sleeping tabs, a built-in ad and tracker blocker, private and Tor tabs, KeePassXC integration – and no telemetry.
</p>

<p align="center">
  <a href="https://github.com/poezi123/poezibrowse/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/poezi123/poezibrowse?label=download&color=0E9C92"></a>
  <a href="https://github.com/poezi123/poezibrowse/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/poezi123/poezibrowse/total?color=7C42DE"></a>
  <img alt="Platform" src="https://img.shields.io/badge/platform-Linux-222222">
  <a href="LICENSE"><img alt="License" src="https://img.shields.io/badge/license-GPL--3.0-555555"></a>
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#features">Features</a> ·
  <a href="#memory">Memory</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="README.de.md">Deutsch</a>
</p>

<p align="center">
  <img src="docs/screenshots/start.png" alt="PoeziBrowse start page with favorites and wallpaper" width="100%">
</p>

---

## What is PoeziBrowse?

Modern browsers grow with every release. PoeziBrowse goes the other way: a small native GTK interface
written in Rust around the WebKit engine (the engine of Safari and GNOME Web). Tabs you are not using
fall asleep and give their memory back, tabs share processes, and ads and trackers are blocked before
they are even downloaded. There is no account, no sync service, no telemetry and nothing running in the
background.

The interface is in German for now.

## Download

<a id="download"></a>

| System | Package | |
|---|---|---|
| **Arch Linux**, Garuda, CachyOS, Manjaro, EndeavourOS | `poezibrowse-0.9.2-1-x86_64.pkg.tar.zst` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse-0.9.2-1-x86_64.pkg.tar.zst) |
| **Ubuntu 24.04+**, Debian 13, Linux Mint 22 | `poezibrowse_0.9.2_amd64.deb` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse_0.9.2_amd64.deb) |
| **Any other Linux** (Fedora, openSUSE, …) | `poezibrowse-0.9.2-linux-x64.tar.gz` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse-0.9.2-linux-x64.tar.gz) |

All versions and checksums (`SHA256SUMS.txt`) are on the
[releases page](https://github.com/poezi123/poezibrowse/releases).

**Requirements:** Linux on x86_64 with glibc 2.39 or newer, GTK 3 and WebKitGTK 4.1 (2.40 or newer) –
that means Ubuntu 24.04, Debian 13, Fedora 40 or any current Arch-based system.

## Installation

<a id="installation"></a>

**Arch Linux and derivatives**

```sh
sudo pacman -U poezibrowse-0.9.2-1-x86_64.pkg.tar.zst
```

**Ubuntu, Debian, Linux Mint** – double-click the file, or:

```sh
sudo apt install ./poezibrowse_0.9.2_amd64.deb
```

**Any other distribution** – install WebKitGTK 4.1 with your package manager first, then (no root needed):

```sh
tar xzf poezibrowse-0.9.2-linux-x64.tar.gz
cd poezibrowse-0.9.2-linux-x64
./install.sh        # adds PoeziBrowse to your app menu (~/.local)
```

**Optional extras:** `tor` for Tor tabs, `keepassxc` to save logins into a KeePassXC database,
`gst-plugin-dav1d` (Arch) for fast AV1 video. The bridge program `lyrebird` from the Tor Project is included.

**Check the download** (optional):

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Features

<a id="features"></a>

<p align="center">
  <img src="docs/screenshots/browse.png" alt="Browsing with the history panel" width="100%">
</p>

**Browsing**
- Tabs with drag and drop, the **+** right next to the last tab, mouse wheel switches tabs
- Favorites bar, favorites on the start page, rename them with a right click
- Sidebar with panels for bookmarks, history and downloads
- Optional address bar suggestions from favorites and history, search with DuckDuckGo, Startpage, Brave, Ecosia, Qwant or Google
- Session restore – restored tabs only load when you open them
- Ctrl + mouse wheel zoom, mouse back/forward buttons, find in page, print, developer tools
- Built-in PDF viewer (PDF.js) – PDFs open in a tab, also from the file manager
- Start page wallpapers: presets or your own picture, with dimming and blur
- Title bar with the animated contour pattern from [PoeziCode](https://github.com/poezi123/poezicode), adjustable frame rate
- Light, dark or system appearance

**Security**
- Logins are remembered, but encrypted: cookies are stored with ChaCha20-Poly1305, the key sits in your PC's TPM (or the system keyring) – never in plain text on disk
- Protection against malware and phishing sites with open lists (URLhaus, Phishing Filter) – no Google, no telemetry; you can still open a page if you trust it
- Warning when your WebKitGTK engine misses security updates, with the right update command for your distribution
- Third-party cookies blocked; optionally delete cookies, cache or history on exit
- Site permissions (camera, microphone, location, notifications) remembered per site and manageable in the settings

**Privacy**
- Ad and tracker blocker (EasyList, EasyPrivacy, EasyList Germany), compiled into WebKit's content blocker, updated weekly; switch it off per site with the shield in the address bar
- YouTube ads are removed from the player data and skipped if one gets through
- Private tabs: no history, and their cookies are deleted when the last private tab closes
- No telemetry, no browser name in the user agent, DNS prefetching off, Intelligent Tracking Prevention on

**Tor tabs**

<p align="center">
  <img src="docs/screenshots/tor.png" alt="Tor tab showing the circuit" width="100%">
</p>

- Open a Tor tab with the onion in the sidebar or <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd>; PoeziBrowse starts its own Tor process
- Built-in bridges from Tor Browser (obfs4, Snowflake, meek) – choose one in the settings, pros and cons are listed right there; your own bridges (incl. webtunnel) work too
- The onion button shows the circuit of the current site – entry, middle and exit relay with country and IP – and gets you a new one with a fresh middle and exit relay
- DNS is resolved by Tor; WebRTC and WebGL are off, the time zone is UTC; every destination gets its own circuit
- HTTPS only: plain `http://` is upgraded or blocked (except .onion), so exit relays can't read along; external links like `magnet:` or `mailto:` are blocked because the opened app would bypass Tor
- Always the strict fingerprinting protection and a Safari user agent

**Privacy**
- Fingerprinting protection (off / standard / strict): canvas and audio fingerprints get per-session noise, GPU and CPU core count are hidden, Global Privacy Control is sent; strict also turns off WebGL, WebRTC, gamepads and speech synthesis and uses UTC and English
- Changeable user agent: Safari (macOS), Chrome or Firefox (Windows) or your own – `navigator.platform` follows along
- Proxy for normal and private tabs: system setting, none, or your own HTTP, HTTPS, SOCKS4 or SOCKS5 proxy with exceptions
- Separate Tor favorites; searches go to the DuckDuckGo onion service
- Links opened from a Tor tab stay in Tor tabs

PoeziBrowse hides your IP address, but the Tor Browser protects much better against browser
fingerprinting. If your safety depends on it, use the Tor Browser.

**Passwords**
- Use your **KeePassXC database** or a new PoeziBrowse database (also `.kdbx`)
- Fills in logins only after you click the key, only on HTTPS and only on the matching site
- Asks before saving new or changed logins – and only after the login worked; KeePassXC itself writes the file
- Password generator from KeePassXC for sign-up forms
- The master password is sealed with your PC's TPM (`systemd-creds`) and asked again every 7 days – or, if you choose, kept only until PoeziBrowse closes, or never remembered at all so the manager stays locked. It is never stored in plain text
- Details: [docs/passwortmanager.md](docs/passwortmanager.md)

## Memory

<a id="memory"></a>

Measured on the same machine with a fresh profile (proportional set size of all processes):

| | speedtest.net |
|---|---|
| Firefox | 654–869 MB |
| **PoeziBrowse** | **~480 MB** |

Most of a browser's memory is used by the web pages themselves, so PoeziBrowse saves where it can:

- Background tabs fall asleep after 10 minutes and free their memory completely
- When the RAM budget (1.5 GB by default) is exceeded, a newly backgrounded tab stays awake for at least one minute. Loading pages, both panes of a split view and linked popup tabs stay awake.
- Up to six tabs of the same website share one web process – a crash never takes other sites with it
- WebKit releases its caches when PoeziBrowse is in the background
- Filter lists are compiled in a short-lived helper process

## Keyboard shortcuts

<a id="keyboard-shortcuts"></a>

| Shortcut | Action |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>T</kbd> / <kbd>Ctrl</kbd>+<kbd>W</kbd> | New tab / close tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>T</kbd> | Reopen closed tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>P</kbd> | Private tab |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>U</kbd> | Tor tab |
| <kbd>Ctrl</kbd>+<kbd>L</kbd> | Address bar |
| <kbd>Ctrl</kbd>+<kbd>D</kbd> | Add to favorites |
| <kbd>Ctrl</kbd>+<kbd>H</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>O</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Y</kbd> | History / bookmarks / downloads panel |
| <kbd>Ctrl</kbd>+<kbd>F</kbd> | Find in page |
| <kbd>Ctrl</kbd>+<kbd>Tab</kbd>, <kbd>Ctrl</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Switch tabs |
| <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Page Up/Down</kbd> | Move tab |
| <kbd>Ctrl</kbd>+<kbd>+</kbd> / <kbd>-</kbd> / <kbd>0</kbd> | Zoom |
| <kbd>F9</kbd> | Show or hide the sidebar |
| <kbd>F11</kbd> / <kbd>F12</kbd> | Full screen / developer tools |

## FAQ

<a id="faq"></a>

**Which engine is active?**

Dual-engine builds show the active engine beside the reload button. The built-in start page uses
WebKit. Your choice under **Einstellungen → Engine für neue Tabs** applies to the first website
in a normal tab. Private and Tor tabs stay on WebKit. **Menü → In anderer Engine öffnen** keeps
the original tab open. The engines have separate cookies and sign-ins. The optional Chromium
build uses its own profile and does not use WebKit's ad blocker.

**What if a sign-in or CAPTCHA stalls in WebKit?**

Under **Einstellungen → WebKit-Kompatibilität**, enter the exact hostname, such as
`login.example.org`. Save, restart PoeziBrowse and start again from the site's home page.
This skips the fingerprint protection and video format scripts on that HTTPS host, which may
make you easier to recognize. It only affects normal tabs outside strict mode. Remove the entry
and restart to undo the change.

**Some WebM videos do not play.**
WebKitGTK 2.52 fails to play VP9 videos embedded directly as WebM files – the same happens in
WebKit's own MiniBrowser. PoeziBrowse tells pages that VP9 is unavailable and switches such videos to
the page's MP4 version when there is one. YouTube is not affected.

**Pages crash or do not load (e.g. on CachyOS).**
Run `poezibrowse --diagnose`. WebKit's web process crashes on pages with video or audio when the
GStreamer plugins are missing; the output names them and the install command for your distribution
(Arch/CachyOS: `sudo pacman -S --needed gst-plugins-good gst-plugins-base gst-libav`). Crashes are
logged in `~/.cache/poezibrowse/crashes.log`.

**Is Tor mode as safe as the Tor Browser?**
No. It hides your IP address and resolves names through Tor, but it does not have the Tor Browser's
protection against fingerprinting.

**Where is my data?**
`~/.local/share/poezibrowse` (history, favorites, session, website data) and
`~/.config/poezibrowse/config.toml` (settings). Both are only readable by your user.

**How do I build it myself?**

```sh
sudo pacman -S rust webkit2gtk-4.1 gtk3 sqlite      # Arch
cargo build --release
./target/release/poezibrowse
```

## License

<a id="license"></a>

PoeziBrowse is free software under the [GNU General Public License v3.0 or later](LICENSE).
