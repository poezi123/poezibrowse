# Changelog

## v0.10.4 – PoeziBrowse

- Fill saved logins from the shared KeePass vault in Chromium after an explicit selection. Keep the existing TPM and session settings and the Tor exclusion. Check HTTPS, the certificate, the active document and form destination before filling.
- Save, update or generate logins in Chromium through a native dialog. No automatic form capture in Chromium.
- Provide a GTK file chooser for Chromium on GitHub release pages. Keep these transfers awake.
- Add a dedicated, optional GitHub CLI upload button for release drafts in normal tabs in both engines. Confirm the repository, tag and files, verify checksums and skip identical assets. Leave publication to the owner.

## v0.10.3 – PoeziBrowse

- Handle external file drops on WebKitGTK even when the engine reports an empty file list. Confirm the destination and selected files before sharing. Leave normal file pickers and internal tab and bookmark drags intact.
- Cancel pending drops when the tab is hidden or navigates. Keep this integration out of Tor tabs.
- Keep tabs awake during recognized WebKit POST, PUT and PATCH transfers.
- Add local drag-and-drop tests for a chat-style editor and file inputs, including cancellation, navigation, multiple files and SHA-256 verification.

## v0.10.2 – PoeziBrowse

- Translate explicitly typed IPv4 and IPv6 listen addresses into loopback destinations in normal and private tabs. Preserve HTTPS, paths, ports, queries and fragments.
- Keep existing Tor pages open when a navigation or embedded frame is denied. Continue to block local targets and wait for Tor readiness.
- Mute closing tabs and unload their documents without terminating processes shared with other tabs.
- Restore the RAM estimate in all five layouts. Animate prompts, panels, settings controls and list entries.
- Ask before remembering WebKit permissions. Scope saved grants to the page origin and cancel pending prompts on navigation or when the view is hidden.
- On Arch-based systems, consult the local Pacman database for WebKitGTK updates and show the distribution's full update command.
- Refresh the DEB dependencies and the per-user Linux archive installer. Include the corresponding browser source in each package.

## v0.10.1 – PoeziBrowse

- Share bar settings across layouts, add six palettes and individual RGB controls, and provide transitions that respect animation and saver settings.
- Replace the small screenshot icon with scalable artwork for the app and built-in pages.
- Preserve manually opened local tabs and support localhost, IPv4 and IPv6 loopback addresses.
- Require explicit TPM storage for the seven-day master password option. Prompt again when sealing fails. Invalidate pending password actions on lock.
- Check HTTPS origin and port again before filling. Confirm related HTTPS hosts individually. Offer a separate WebKit tab from Chromium.
- Keep Tor bookmarks in Tor tabs, disable the password manager there and wait for a ready Tor process. Request the Linux sandbox for Chromium and fall back to WebKit when prerequisites are missing.

## v0.10.0 – PoeziBrowse

- Added five live layouts, including vertical tabs and the previous classic layout. Glass is the default.
- Load large lists progressively, move address suggestions off the GTK loop, cache site icons and avoid polling inactive Chromium tabs.
- Keep form submissions, redirects and popups in their original engine. Preserve site exceptions while filters load.
- Use the poezibrowse package, command, application ID and profile. Bundle the matching CEF libraries for Arch Linux.

## v0.9.2 – GPU rendering back on NVIDIA, YouTube crash fixed / GPU-Darstellung auf NVIDIA zurück, YouTube-Absturz behoben

**English**

- **Much faster on NVIDIA + Wayland:** 0.9.1 switched off WebKit's GPU compositing there, so pages were drawn on the CPU. It is back on (WebKitGTK 2.54 and newer). On an animation-heavy test page this is the difference between about 4 and 60 frames per second.
- **YouTube crash fixed:** the tab crashed when a page started a view transition while GPU compositing was unavailable. That combination can no longer happen: with hardware acceleration switched off, view transitions are hidden from pages.
- **Chromium tabs react faster:** the engine is now driven on demand instead of on a fixed 10 ms timer, only changed screen areas are copied, and the frame rate follows the monitor (up to 120 Hz).
- **PoeziIntercept now holds background requests in WebKit tabs:** `fetch`, XHR and beacons are held like page loads – for example when you switch videos on YouTube. Images, scripts and style sheets can only be held in Chromium tabs.
- The crash guard for view transitions also applies on systems where OpenGL cannot be initialised at all. Chromium no longer forces Vulkan on NVIDIA, which did not work on Wayland.
- The animated title bar no longer keeps the window's frame clock running at the monitor's full refresh rate.

**Deutsch**

- **Deutlich schneller auf NVIDIA + Wayland:** 0.9.1 hatte dort die GPU-Darstellung von WebKit abgeschaltet, Seiten wurden auf der CPU gezeichnet. Sie ist wieder an (WebKitGTK 2.54 und neuer). Auf einer Testseite mit vielen Animationen ist das der Unterschied zwischen etwa 4 und 60 Bildern pro Sekunde.
- **YouTube-Absturz behoben:** Der Tab stürzte ab, wenn eine Seite eine View Transition startete, während die GPU-Darstellung nicht verfügbar war. Diese Kombination gibt es nicht mehr: Bei abgeschalteter Hardwarebeschleunigung werden View Transitions vor Seiten verborgen.
- **Chromium-Tabs reagieren schneller:** Die Engine wird jetzt bei Bedarf angetrieben statt über einen festen 10-ms-Timer, es werden nur geänderte Bildbereiche kopiert, und die Bildrate folgt dem Monitor (bis 120 Hz).
- **PoeziIntercept hält in WebKit-Tabs jetzt auch Hintergrund-Anfragen an:** `fetch`, XHR und Beacons werden wie Seitenaufrufe angehalten – zum Beispiel beim Wechsel des Videos auf YouTube. Bilder, Skripte und Stylesheets lassen sich nur in Chromium-Tabs anhalten.
- Der Absturzschutz für View Transitions greift auch auf Systemen, auf denen sich OpenGL gar nicht initialisieren lässt. Chromium erzwingt auf NVIDIA kein Vulkan mehr, das funktionierte unter Wayland nicht.
- Die animierte Titelleiste hält den Bildtakt des Fensters nicht mehr dauerhaft auf der vollen Bildwiederholrate des Monitors.

## v0.9.1 – second engine: Chromium / zweite Engine: Chromium

**English**

- **Fixed slow rendering, blank pages and missing window buttons on Wayland + NVIDIA:** the app no longer forces X11, so GTK keeps native Wayland and hardware acceleration works again.
- **Fixed repeated crashes on video sites (e.g. YouTube) on NVIDIA under Wayland** by turning off the DMA-BUF renderer there.
- **Second browser engine, switchable in the settings:** besides WebKit you can now pick **Chromium** (Blink, via CEF) under **Settings → Engine for new tabs**. It is meant for pages WebKit struggles with (some captchas, ChatGPT voice chat). Internal pages and private/Tor tabs stay on WebKit.
- Chromium tabs render offscreen and are composited into the window. **Hardware acceleration** (Settings) uses the GPU for smoother scrolling; turn it off if pages stay black on your graphics driver, then Chromium renders in software.
- **PoeziIntercept works in Chromium tabs too:** the request log shows every request, and the intercept mode can now hold **every** request – forward, drop or redirect them – the same panel as for WebKit. Find-in-page and mute now work in Chromium tabs as well.
- Chromium is bundled in the `.deb` and `.tar.gz`; the Arch package uses the system `cef`.

**Deutsch**

- **Langsames Rendern, leere Seiten und fehlende Fensterbuttons auf Wayland + NVIDIA behoben:** Die App erzwingt kein X11 mehr, GTK bleibt nativ auf Wayland und die Hardwarebeschleunigung funktioniert wieder.
- **Wiederholte Abstürze auf Video-Seiten (z. B. YouTube) auf NVIDIA unter Wayland behoben**, indem dort der DMA-BUF-Renderer abgeschaltet wird.
- **Zweite Browser-Engine, in den Einstellungen umschaltbar:** Neben WebKit gibt es jetzt **Chromium** (Blink, über CEF) unter **Einstellungen → Engine für neue Tabs**. Gedacht für Seiten, mit denen WebKit Probleme hat (manche Captchas, ChatGPT-Sprachchat). Interne Seiten sowie private und Tor-Tabs bleiben auf WebKit.
- Chromium-Tabs rendern offscreen und werden ins Fenster gezeichnet. **Hardwarebeschleunigung** (Einstellungen) nutzt die GPU für flüssigeres Scrollen; bei schwarzen Seiten auf deinem Grafiktreiber abschalten, dann rendert Chromium per Software.
- **PoeziIntercept funktioniert auch in Chromium-Tabs:** Der Verlauf zeigt alle Anfragen, und der Intercept-Modus kann jetzt **jede** Anfrage anhalten – weiterleiten, verwerfen oder umleiten – dasselbe Panel wie bei WebKit. Seitensuche und Stummschalten funktionieren jetzt ebenfalls in Chromium-Tabs.
- Chromium ist im `.deb` und `.tar.gz` enthalten; das Arch-Paket nutzt das System-`cef`.

## v0.8.2 – captchas / Captchas

**English**

- Captchas work more reliably: the fingerprinting protection is no longer applied inside captcha frames (Google reCAPTCHA, hCaptcha, Cloudflare challenges).

**Deutsch**

- Captchas funktionieren zuverlässiger: Der Fingerprint-Schutz wird nicht mehr in Captcha-Frames angewendet (Google reCAPTCHA, hCaptcha, Cloudflare-Challenges).

## v0.8.1 – engine-only update command / nur-Engine-Update-Befehl

**English**

- The "WebKitGTK is outdated" warning now offers a command that updates only the engine, not the whole system (e.g. `sudo pacman -S webkit2gtk-4.1`).

**Deutsch**

- Die Warnung „WebKitGTK ist veraltet" zeigt jetzt einen Befehl, der nur die Engine aktualisiert, nicht das ganze System (z. B. `sudo pacman -S webkit2gtk-4.1`).

## v0.8.0 – security tools, certificates, better settings / Sicherheits-Werkzeuge, Zertifikate, bessere Einstellungen

**English**

- **Invalid certificates can now be allowed:** the warning page has an "Allow anyway" button for your own devices (router, NAS …). Allowed certificates are listed under Settings → Certificates, where you can block them again.
- **PoeziIntercept** (sidebar): a built-in request tool for authorized security testing, in an adjustable split next to the page – a request log, a repeater (edit method/URL/headers/body, resend via libsoup, raw response + missing-security-header check), an intruder (fuzz a marked `§` position with built-in OWASP payload lists: XSS, SQLi, path traversal, command injection, SSTI) and an intercept mode (hold page loads/form submits, then forward/edit/drop; closing wipes the captured log).
- **Terminal** (sidebar): a real terminal in the same adjustable split, using the system vte, with Ctrl+V paste and Ctrl+Shift+C copy.
- **Split view:** drag a tab onto the middle of another to show both side by side in an adjustable split; end it with the "Teilen beenden" button, by dragging a tab out, closing one, or switching tab.
- **Favourites** can be reordered by dragging, in the bar and in a new overflow dropdown; what doesn't fit moves into the dropdown.
- **Video mode** setting (Auto/Compatible/Software/GPU) against green or flickering video on NVIDIA; more animations that follow the browser's own "Animations" setting.
- **Downloads:** your system's save dialog now appears, plus optional folder rules (e.g. mp3 files from a site straight into a chosen folder).
- **Settings** got a search box and chapter-navigation buttons. New security options (their own chapter, not a separate page): HTTPS-only with exceptions, WebRTC off, local-network protection (SSRF-hardened against decimal/octal/short IP forms), JavaScript JIT off.
- Hide favourites on the new-tab page; animations can be tuned or turned off.
- **Efficiency:** request logging only runs while PoeziIntercept is open; the title-bar animation pauses when the window is unfocused; the RAM readout polls lighter and pauses in the background.
- The package now depends on vte (terminal).

**Deutsch**

- **Ungültige Zertifikate lassen sich jetzt zulassen:** Die Warnseite hat einen Button „Trotzdem zulassen“ für eigene Geräte (Router, NAS …). Zugelassene Zertifikate stehen unter Einstellungen → Zertifikate und lassen sich dort wieder blockieren.
- **PoeziIntercept** (Seitenleiste): ein eingebautes Request-Werkzeug für autorisierte Sicherheitstests, in einem anpassbaren Split neben der Seite – ein Request-Verlauf, ein Repeater (Methode/URL/Header/Body bearbeiten, über libsoup senden, rohe Antwort mit Prüfung fehlender Sicherheits-Header) und ein Intruder (fuzzt eine mit `§` markierte Stelle über eingebaute OWASP-Listen: XSS, SQLi, Path Traversal, Command Injection, SSTI).
- **Terminal** (Seitenleiste): ein echtes Terminal im selben anpassbaren Split, über das System-vte, mit Strg+V einfügen und Strg+Umschalt+C kopieren. Der Intercept-Modus hält Anfragen an und lässt dich weiterleiten/bearbeiten/verwerfen.
- **Geteilte Ansicht:** einen Tab auf die Mitte eines anderen ziehen → beide nebeneinander, Trennlinie verschiebbar; beenden per „Teilen beenden", Tab herausziehen, einen schließen oder anderen Tab anklicken.
- **Favoriten** lassen sich per Ziehen sortieren, in der Leiste und in einem neuen Dropdown; was nicht in die Leiste passt, wandert ins Dropdown.
- **Video-Darstellung** (Automatisch/Kompatibel/Software/GPU) gegen grüne oder flackernde Videos auf NVIDIA; mehr Animationen, die der browser-eigenen „Animationen"-Einstellung folgen.
- **Downloads:** Der Speichern-Dialog des Systems erscheint jetzt, dazu optionale Ordner-Regeln (z. B. MP3s von einer Seite direkt in einen gewählten Ordner).
- **Einstellungen** haben eine Suche und Kapitel-Buttons bekommen. Neue Sicherheits-Optionen (eigenes Kapitel, keine eigene Seite): Nur HTTPS mit Ausnahmen, WebRTC aus, Schutz des lokalen Netzwerks, JavaScript-JIT aus.
- Favoriten auf der Startseite ausblenden; Animationen einstellbar oder abschaltbar.
- **Effizienz:** Request-Mitschnitt läuft nur bei offenem PoeziIntercept; die RAM-Anzeige fragt alle 5 s statt 3 s ab und scannt nicht mehr jedes Mal ganz /proc (die Prozessliste wird zwischengespeichert, voller Scan nur noch etwa einmal pro Minute).
- Das Paket hängt jetzt von vte (Terminal) ab.

## v0.7.1 – no more freezes / keine Hänger mehr

**English**

- **Fixed the browser freezing for a moment again and again** (no clicks, no scrolling, cursor stuck): since 0.7.0 the login key was decrypted with the TPM on the main thread every time a site changed a cookie – about 0.6 s each time. The key is now decrypted once in the background at startup, encryption and writing run in a background thread, and saving happens at most every 30 seconds.
- Permission questions (camera, location, notifications …) no longer block the window – a hidden dialog on another monitor could freeze it under tiling window managers like Hyprland.
- **Green videos on NVIDIA:** video frames no longer go through WebKit's DMA-BUF video sink on NVIDIA.
- **Less CPU for videos:** without the fast dav1d decoder, AV1 is no longer offered to sites, so YouTube uses VP9 or H.264 instead of the slow aom decoder. The Arch package now depends on gst-plugin-dav1d.
- Ad-block rule lists are only swapped when they actually change, not on every navigation.

**Deutsch**

- **Behoben: Der Browser fror immer wieder kurz ein** (kein Klick, kein Scrollen, Cursor reagiert nicht): Seit 0.7.0 wurde der Login-Schlüssel bei jeder Cookie-Änderung einer Seite im Hauptthread mit dem TPM-Chip entschlüsselt – jedes Mal rund 0,6 s. Jetzt wird er einmal beim Start im Hintergrund entschlüsselt, Verschlüsseln und Schreiben laufen in einem Hintergrund-Thread, gespeichert wird höchstens alle 30 Sekunden.
- Berechtigungsfragen (Kamera, Standort, Benachrichtigungen …) blockieren das Fenster nicht mehr – ein versteckter Dialog auf einem anderen Monitor konnte es unter Tiling-Fenstermanagern wie Hyprland einfrieren.
- **Grüne Videos auf NVIDIA:** Videobilder laufen auf NVIDIA nicht mehr über WebKits DMA-BUF-Videoausgabe.
- **Weniger CPU bei Videos:** Ohne den schnellen dav1d-Decoder wird Seiten kein AV1 mehr angeboten, YouTube nimmt dann VP9 oder H.264 statt des langsamen aom-Decoders. Das Arch-Paket hängt jetzt von gst-plugin-dav1d ab.
- Werbeblocker-Listen werden nur noch ausgetauscht, wenn sich wirklich etwas ändert, nicht bei jedem Seitenwechsel.

## v0.7.0 – faster, safer, logins remembered / schneller, sicherer, Logins bleiben

**English**

- **Logins are remembered – encrypted.** WebKit never kept cookies on disk, so you had to sign in again after every restart (e.g. GitHub). PoeziBrowse now saves them itself, encrypted with ChaCha20-Poly1305; the key is sealed with the TPM (systemd-creds) or the system keyring. Nothing is stored in plain text.
- **About 10 % faster page loads** (measured three times on 12 page loads): leaner cosmetic ad-block rules (only site-specific ones) and the bigger cache are now the default.
- **New tabs open about three times faster** (75 instead of 237 ms): a web process is kept warm.
- **Malware and phishing protection** with URLhaus and the Phishing Filter, checked before any request leaves the browser; "open anyway" for the session.
- **Warning when WebKitGTK is outdated**, with the update command for your distribution (checked at most once a day).
- **Cookie policy** (third-party cookies blocked by default) and **delete on exit** for cookies, cache and history.
- **Site permissions** are remembered per site and can be changed or removed in the settings.
- The about page lists the last page load times.
- Every new option can be switched in the settings.

**Deutsch**

- **Logins werden gemerkt – verschlüsselt.** WebKit hat Cookies nie dauerhaft gespeichert, deshalb musstest du dich nach jedem Neustart neu anmelden (z. B. bei GitHub). PoeziBrowse speichert sie jetzt selbst, verschlüsselt mit ChaCha20-Poly1305; der Schlüssel ist mit dem TPM-Chip (systemd-creds) oder dem Schlüsselbund gesichert. Nichts liegt im Klartext.
- **Seiten laden rund 10 % schneller** (dreimal gemessen mit 12 Seitenaufrufen): schlankere Ausblende-Regeln des Werbeblockers (nur seitenspezifische) und der größere Cache sind jetzt Standard.
- **Neue Tabs öffnen etwa dreimal so schnell** (75 statt 237 ms): ein Web-Prozess wird bereitgehalten.
- **Schutz vor Schad- und Phishing-Seiten** mit URLhaus und Phishing Filter, geprüft bevor eine Anfrage den Browser verlässt; „Trotzdem öffnen“ für die Sitzung.
- **Warnung bei veraltetem WebKitGTK** mit dem Update-Befehl für deine Distribution (höchstens einmal am Tag geprüft).
- **Cookie-Regel** (Drittanbieter-Cookies standardmäßig blockiert) und **Löschen beim Beenden** für Cookies, Cache und Verlauf.
- **Website-Berechtigungen** werden pro Seite gemerkt und lassen sich in den Einstellungen ändern oder entfernen.
- Die Seite „Über PoeziBrowse“ zeigt die letzten Ladezeiten.
- Jede neue Option ist in den Einstellungen schaltbar.

## v0.6.0 – proxy, fingerprinting protection, user agent / Proxy, Fingerprinting-Schutz, User-Agent

**English**

- **Proxy** for normal and private tabs: system setting, none, or your own HTTP, HTTPS, SOCKS4 or SOCKS5 proxy with exceptions – applied immediately.
- **Fingerprinting protection** (off / standard / strict, standard by default): per-session noise on canvas and audio fingerprints, hidden GPU and CPU core count, screen size without the panel, Global Privacy Control. Strict also disables WebGL, WebRTC, gamepads and speech synthesis and uses UTC and English.
- **User agent** can be changed: Safari (macOS), Chrome or Firefox (Windows) or your own; `navigator.platform` matches.
- **Tor hardening:** HTTPS only (plain HTTP is upgraded or blocked, .onion excepted), stream isolation per destination, external URI schemes (`magnet:`, `mailto:` …) blocked, always strict fingerprinting protection with a Safari user agent.

**Deutsch**

- **Proxy** für normale und private Tabs: wie im System, keiner, oder ein eigener HTTP-, HTTPS-, SOCKS4- oder SOCKS5-Proxy mit Ausnahmen – wirkt sofort.
- **Schutz vor Fingerprinting** (aus / Standard / streng, Standard ist voreingestellt): Canvas- und Audio-Fingerprints werden pro Sitzung verrauscht, Grafikkarte und Prozessorkerne verborgen, Bildschirmgröße ohne Leiste, Global Privacy Control. Streng schaltet zusätzlich WebGL, WebRTC, Gamepads und Sprachausgabe ab und nutzt UTC und Englisch.
- **User-Agent** änderbar: Safari (macOS), Chrome oder Firefox (Windows) oder ein eigener; `navigator.platform` passt dazu.
- **Tor abgesichert:** Nur HTTPS (HTTP wird umgestellt oder blockiert, .onion ausgenommen), eigene Verbindung pro Ziel, fremde Link-Arten (`magnet:`, `mailto:` …) blockiert, immer strenger Fingerprinting-Schutz mit Safari-User-Agent.

## v0.5.1

- **Fixed YouTube and other video pages crashing on NVIDIA under Wayland with WebKitGTK 2.54:** the DMA-BUF workaround from 0.4.2 makes WebKitGTK 2.54 abort as soon as a page needs accelerated compositing. It is now only used with older WebKitGTK versions.
- **YouTube und andere Videoseiten stürzen auf NVIDIA unter Wayland mit WebKitGTK 2.54 nicht mehr ab:** Der DMA-BUF-Workaround aus 0.4.2 lässt WebKitGTK 2.54 abbrechen, sobald eine Seite beschleunigtes Compositing braucht. Er wird nur noch bei älteren WebKitGTK-Versionen benutzt.

## v0.5.0 – built-in Tor bridges / eingebaute Tor-Brücken

**English**

- **Built-in Tor bridges:** obfs4, Snowflake and meek from Tor Browser 15.0.24, chosen from a menu in the settings with the pros and cons of each. The bridge program `lyrebird` from the Tor Project's signed expert bundle now ships with every package – no extra packages needed on any distribution.
- **"New circuit" really gets a new circuit:** PoeziBrowse now gives Tor fresh SOCKS credentials, so WebKit drops its open connections and Tor builds a new path with a different middle and exit relay. Before, the old connections were reused and the IP stayed the same.
- **Circuit view shows the right relays:** a background watcher remembers which circuit each site used; the exit shown now matches the IP the site sees. Relay nicknames are gone – you see country and IP.
- **Copy image** now puts only the image on the clipboard. Before, the image link came along as text and many apps pasted the link instead of the picture.
- **Address bar suggestions are off by default** and can be switched on in the settings.
- Tor settings show the install command for your distribution; Tor restarts by itself when you change the bridge.

**Deutsch**

- **Eingebaute Tor-Brücken:** obfs4, Snowflake und meek aus dem Tor Browser 15.0.24, auswählbar in den Einstellungen, mit Vor- und Nachteilen jeder Brücke. Das Brücken-Programm `lyrebird` aus dem signierten Expert Bundle des Tor-Projekts ist jetzt in jedem Paket – auf keiner Distribution braucht es Zusatzpakete.
- **„Neue Verbindung“ holt wirklich eine neue:** PoeziBrowse gibt Tor neue SOCKS-Zugangsdaten, dadurch verwirft WebKit seine offenen Verbindungen und Tor baut einen neuen Weg mit anderer Mitte und anderem Ausgang. Vorher wurden die alten Verbindungen weiterbenutzt und die IP blieb gleich.
- **Die Anzeige zeigt die richtigen Knoten:** Ein Wächter im Hintergrund merkt sich, über welche Verbindung jede Seite lief; der angezeigte Ausgang passt jetzt zur IP, die die Seite sieht. Statt der Spitznamen der Knoten siehst du Land und IP.
- **Bild kopieren** legt jetzt nur das Bild in die Zwischenablage. Vorher kam der Bildlink als Text mit, und viele Programme haben den Link statt des Bildes eingefügt.
- **Vorschläge in der Adressleiste sind standardmäßig aus** und lassen sich in den Einstellungen einschalten.
- Die Tor-Einstellungen zeigen den Installationsbefehl für deine Distribution; Tor startet neu, wenn du die Brücke wechselst.

## v0.4.2 – no more tearing on NVIDIA / keine Bildfehler mehr mit NVIDIA

**English**

- **Fixed a horizontal line while scrolling on NVIDIA under Wayland:** PoeziBrowse now shows web pages without WebKit's DMA-BUF renderer on NVIDIA + Wayland, which showed half-drawn frames. Set `WEBKIT_DISABLE_DMABUF_RENDERER=0` to get the old behaviour. `--diagnose` shows which mode is active.
- Removed the DNS prefetching switch – it does nothing in current WebKitGTK and only printed a warning.

**Deutsch**

- **Waagerechter Strich beim Scrollen mit NVIDIA unter Wayland behoben:** PoeziBrowse zeigt Webseiten auf NVIDIA + Wayland jetzt ohne WebKits DMA-BUF-Renderer an, der halb gezeichnete Bilder angezeigt hat. Mit `WEBKIT_DISABLE_DMABUF_RENDERER=0` gibt es das alte Verhalten. `--diagnose` zeigt, welcher Modus aktiv ist.
- DNS-Vorabauflösung entfernt – sie tut in aktuellem WebKitGTK nichts und hat nur eine Warnung ausgegeben.

## v0.4.1 – stability on all distributions / Stabilität auf allen Distributionen

**English**

- **Fixed crashes on CachyOS and other minimal installs:** WebKit's web process crashes on every page with video or audio when GStreamer's `autoaudiosink` (gst-plugins-good) is missing. The packages now depend on gst-plugins-good, gst-plugins-base, gst-libav and glib-networking, and PoeziBrowse checks on start and shows the install command for your distribution.
- **Crashes stay contained:** only tabs of the same website share a web process, so one crashing page no longer takes other tabs with it. A crashed tab reloads once by itself, otherwise it shows what happened and a reload button.
- **The main window no longer crashes** when a web process dies (the crash handler now runs after WebKit's signal has finished).
- **Master password: new setting "remember"** – 7 days (TPM), until PoeziBrowse is closed, or never: the password manager stays locked and asks for the KeePassXC master password every time.
- Own fallback icons, so the interface works with every icon theme (e.g. Adwaita 50 without `text-html-symbolic`).
- `poezibrowse --diagnose` shows WebKitGTK version, sandbox, TLS, missing video plugins and the matching install command; crashes are logged in `~/.cache/poezibrowse/crashes.log`.
- **PDF viewer:** PDFs open directly in a tab (PDF.js built into WebKitGTK) instead of being downloaded; PoeziBrowse can be chosen to open PDF files.
- **Broken font configuration is detected:** WebKit crashes on many pages (e.g. Amazon) when fontconfig has no default font. PoeziBrowse checks this on start and shows the repair command.
- **Smoother:** the RAM display no longer reads `smaps_rollup`, which locked each web process's memory for up to 14 ms every 3 seconds; the back/forward cache is always on, so going back is instant.
- Tested on Garuda, CachyOS, Ubuntu 24.04, Debian 13, Fedora 44 and openSUSE Tumbleweed.

**Deutsch**

- **Abstürze auf CachyOS und anderen schlanken Installationen behoben:** Fehlt GStreamers `autoaudiosink` (gst-plugins-good), stürzt WebKits Web-Prozess auf jeder Seite mit Video oder Ton ab. Die Pakete hängen jetzt von gst-plugins-good, gst-plugins-base, gst-libav und glib-networking ab, und PoeziBrowse prüft beim Start und zeigt den Installationsbefehl für deine Distribution.
- **Abstürze bleiben eingegrenzt:** Nur Tabs derselben Website teilen sich einen Web-Prozess, ein abstürzender Tab reißt keine anderen mehr mit. Ein abgestürzter Tab lädt sich einmal selbst neu, sonst zeigt er, was passiert ist, und einen Neu-laden-Knopf.
- **Das Hauptfenster stürzt nicht mehr ab**, wenn ein Web-Prozess stirbt.
- **Master-Passwort: neue Einstellung „merken“** – 7 Tage (TPM), bis PoeziBrowse geschlossen wird, oder nie: der Passwortmanager bleibt gesperrt und fragt jedes Mal nach dem KeePassXC-Master-Passwort.
- Eigene Ersatz-Symbole, damit die Oberfläche mit jedem Icon-Theme funktioniert (z. B. Adwaita 50 ohne `text-html-symbolic`).
- `poezibrowse --diagnose` zeigt WebKitGTK-Version, Sandbox, TLS, fehlende Video-Plugins und den passenden Installationsbefehl; Abstürze landen in `~/.cache/poezibrowse/crashes.log`.
- **PDF-Betrachter:** PDFs öffnen sich direkt im Tab (in WebKitGTK eingebautes PDF.js), statt heruntergeladen zu werden; PoeziBrowse kann zum Öffnen von PDF-Dateien gewählt werden.
- **Kaputte Schrift-Konfiguration wird erkannt:** Findet fontconfig keine Standardschrift, stürzt WebKit auf vielen Seiten ab (z. B. Amazon). PoeziBrowse prüft das beim Start und zeigt den Reparaturbefehl.
- **Flüssiger:** Die RAM-Anzeige liest nicht mehr `smaps_rollup`, das alle 3 Sekunden den Speicher jedes Web-Prozesses für bis zu 14 ms gesperrt hat; der Zurück/Vor-Cache ist immer an, Zurück geht sofort.
- Getestet auf Garuda, CachyOS, Ubuntu 24.04, Debian 13, Fedora 44 und openSUSE Tumbleweed.

## v0.4.0 – first public release / erste öffentliche Version

**English**

- **Lean WebKit browser in Rust** with a native GTK interface in the dark PoeziCode look and the animated contour title bar.
- **Memory saving:** background tabs fall asleep after 10 minutes, a RAM budget puts the least recently used tab to sleep, up to six tabs share one web process, caches are released when PoeziBrowse is in the background.
- **Ad and tracker blocker** (EasyList, EasyPrivacy, EasyList Germany) in WebKit's content blocker, per-site switch, YouTube ad removal.
- **Private tabs** and **Tor tabs** with bridges (obfs4, webtunnel, meek, Snowflake), circuit view with entry, middle and exit relay, separate Tor favorites.
- **Password manager** for KeePassXC databases or an own `.kdbx` database: fill after a click, save after a yes, KeePassXC password generator, master password sealed with the TPM and asked again every 7 days.
- **Favorites bar**, start page with favorites and wallpapers, sidebar with bookmarks, history and downloads.
- Tabs with drag and drop, session restore, Ctrl + mouse wheel zoom, mouse back/forward buttons, find in page, print, developer tools.
- Workaround for WebKitGTK failing to play VP9 WebM videos.

**Deutsch**

- **Schlanker WebKit-Browser in Rust** mit nativer GTK-Oberfläche im dunklen PoeziCode-Stil und wandernder Höhenlinien-Fensterleiste.
- **RAM sparen:** Hintergrund-Tabs schlafen nach 10 Minuten ein, ein RAM-Budget legt den am längsten unbenutzten Tab schlafen, bis zu sechs Tabs teilen sich einen Web-Prozess, Caches werden freigegeben, wenn PoeziBrowse im Hintergrund ist.
- **Werbe- und Trackerblocker** (EasyList, EasyPrivacy, EasyList Germany) im Content-Blocker von WebKit, pro Seite abschaltbar, YouTube-Werbung wird entfernt.
- **Private Tabs** und **Tor-Tabs** mit Brücken (obfs4, webtunnel, meek, Snowflake), Anzeige von Eingangs-, Mittel- und Ausgangsknoten, eigene Tor-Favoriten.
- **Passwortmanager** für KeePassXC-Datenbanken oder eine eigene `.kdbx`-Datenbank: Ausfüllen nach Klick, Speichern nach „Ja“, Passwort-Generator von KeePassXC, Master-Passwort mit dem TPM-Chip verschlüsselt und alle 7 Tage neu abgefragt.
- **Favoritenleiste**, Startseite mit Favoriten und Hintergründen, Seitenleiste mit Lesezeichen, Verlauf und Downloads.
- Tabs mit Drag & Drop, Sitzung wiederherstellen, Zoom mit Strg + Mausrad, Daumentasten der Maus, Suchen auf der Seite, Drucken, Entwicklerwerkzeuge.
- Workaround dafür, dass WebKitGTK VP9-WebM-Videos nicht abspielt.
