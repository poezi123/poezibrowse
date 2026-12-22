<p align="center"><img src="packaging/linux/io.github.poezi123.PoeziBrowse.svg" width="64" alt="PoeziBrowse"></p>

## PoeziBrowse 0.10.4 für Linux x86_64

Auf Garuda und Arch heißen Paket und Befehl `poezibrowse`. Diese Version verwendet das bestehende PoeziBrowse-Profil unter `~/.config/poezibrowse`, `~/.local/share/poezibrowse` und `~/.cache/poezibrowse`. Die separate Testversion behält ihr eigenes Profil.

```sh
sudo pacman -U ./poezibrowse-0.10.4-1-x86_64.pkg.tar.zst
poezibrowse
```

### Oberfläche

Unter **Einstellungen → Design** zwischen A · Kompakt, B · Glas (Vorgabe), C · Seitenleiste, D · Kombi und E · Klassisch wechseln. Alle Designs teilen sich die Schalter für die Favoritenleiste und die linke Seitenleiste. Die Favoriten auf der Startseite haben eine eigene Einstellung. Unter **Farben** eine der sechs Paletten auswählen oder Akzent, Leisten und Startseite einzeln anpassen. **Original** stellt die jeweiligen Designfarben wieder her. Mit **Speichern** übernehmen. Ein eigenes Hintergrundbild hat Vorrang. Der Sparmodus schaltet Animationen ab.

### Passwörter und Verbindungen

- In neuen Profilen ist **Nie – jedes Mal fragen** voreingestellt. **Bis PoeziBrowse geschlossen wird** nutzt den Arbeitsspeicher. **Bis zu 7 Tage** setzt TPM 2.0 und eine erfolgreiche benutzergebundene Ver- und Entschlüsselung mit systemd-creds voraus. Andernfalls gilt die Eingabe für den einzelnen Vorgang. Alte automatisch verschlüsselte Master-Passwörter werden nach dem Update nicht geladen. Halte dein Master-Passwort bereit. Die KDBX-Datei bleibt erhalten.
- Der Schlüsselbund ist eine Ausweichmöglichkeit für Cookie- und Indexschlüssel. Zum Hinzufügen oder Ändern von Einträgen ist das Paket `keepassxc` erforderlich.
- Auf der geladenen HTTPS-Seite den Schlüssel anklicken und einen Eintrag wählen. Chromium und WebKit nutzen denselben KDBX-Tresor mit den gleichen Einstellungen für TPM und Sperren. Eine übergeordnete Domain erfordert eine zusätzliche Bestätigung. Bei HTTP kannst du die Seite in einem neuen HTTPS-Tab öffnen.
- Chromium prüft den aktiven Tab, die Adresse einschließlich Port, das Zertifikat und das Hauptdokument. Nur sichtbare Passwortfelder mit gleichem Formularursprung sind zulässig. Ein Wechsel der Seite oder des Tabs verwirft die Auswahl. Schließe vor dem Ausfüllen die Entwicklerwerkzeuge. Für neue Einträge unter dem Schlüssel **Login speichern oder Passwort erzeugen** wählen. Das Speichern und Aktualisieren erfolgt in Chromium auf ausdrücklichen Wunsch im Browserdialog. Der Browser liest dort keine abgeschickten Formulare aus.
- Direkt eingegebene lokale Adressen wie `localhost:3000` bleiben erreichbar. Ein Tor-Tab blockiert lokale Ziele, nutzt temporären Webspeicher und bietet keinen Passwortmanager. Zum Verbinden wird das Paket `tor` benötigt. Tor-Favoriten und Downloads bleiben erhalten. PoeziBrowse bietet nicht die Anonymitätseigenschaften des Tor Browsers.
- WebKit ist voreingestellt. Die optionale Chromium-Engine fordert die Linux-Sandbox an. Schlägt die Vorprüfung fehl, öffnet PoeziBrowse die Seite in WebKit.

Quellcode und Build-Dateien liegen nach der Installation in `/usr/share/doc/poezibrowse/Quellcode.tar.gz`. Für die Installation ist kein Patch nötig. Zum Bauen aus diesem Checkout im Verzeichnis `packaging/arch` den Befehl `makepkg -si` ausführen. Für lokale Prüfungen siehe `tests/navigation_smoke.py`, `tests/tor_offline.py` und `tests/interaction_bench.py`.

### GitHub-Releases in 0.10.4

Im normalen Tab auf der Release-Seite des Repositorys erscheint **Release-Upload** neben der Adressleiste. Dieser Weg ist unabhängig vom Webformular und braucht die GitHub-CLI. Unter Garuda installierst du sie mit `sudo pacman -S --needed github-cli`, unter Debian mit `sudo apt install gh`. Melde dich einmal mit `gh auth login --hostname github.com --web` an. Das Konto der CLI kann von deinem Browserkonto abweichen.

1. Pushe zuerst deinen Git-Tag und öffne die Releases deines Repositorys.
2. Klicke **Release-Upload**, wähle bis zu 32 Dateien und gib unten den Tag ein, zum Beispiel `v0.10.4`. Verwende einfache Paketnamen aus Buchstaben, Ziffern, Punkt, Unterstrich oder Bindestrich.
3. Prüfe Repository, Tag und Dateien und bestätige **In Entwurf hochladen**. Bleibe bis zur Bestätigung im Browser. Vorhandene Dateien werden anhand der Größe und SHA-256 geprüft. Der Browser überschreibt keine Anhänge.
4. Öffne anschließend die Liste der Releases und bearbeite den Entwurf. Prüfe Titel und Beschreibung und veröffentliche ihn selbst. Ungespeicherte Eingaben im GitHub-Webformular werden nicht übernommen.

Das ursprüngliche GitHub-Formular kann in WebKit weiterhin Fehler melden. Chromium verwendet für die Dateiauswahl bei GitHub-Releases auch ohne die CLI einen lokalen GTK-Dialog.

### Dateien hochladen

In normalen und privaten WebKit-Tabs kannst du Dateien aus dem Dateimanager auf das Upload-Feld einer HTTPS-Seite oder eines lokalen Testservers ziehen. Prüfe Ziel und Dateiliste im Browserdialog und klicke auf **Übergeben**. Beim Abbrechen oder Wechseln der Seite wird die Auswahl verworfen. Ein Dateidrop soll keinen Download der lokalen Datei auslösen. Die Übergabe funktioniert für bis zu 64 reguläre Dateien im Hauptdokument. Ordner, eingebettete Fremdseiten und Tor-Tabs sind ausgenommen.

Die Webseite entscheidet, welche Dateien sie annimmt. Verwende bei Bedarf ihre Dateiauswahl. PoeziBrowse legt Tabs mit erkannten laufenden Uploads nicht automatisch schlafen.

### Änderungen aus 0.10.2

Bei manueller Eingabe wird `0.0.0.0:8030` zu `http://127.0.0.1:8030` und `[::]:8030` zu `http://[::1]:8030`. Ein ausdrücklich eingegebenes `https://` bleibt erhalten. Das gilt für normale und private Tabs. Tor blockiert lokale Ziele weiterhin. Ein blockierter eingebetteter Inhalt ersetzt die offene Seite im Tor-Tab nicht mehr durch die Startseite.

Alle fünf Designs zeigen die RAM-Schätzung. Beim Schließen wird der Tab stummgeschaltet und die Seite entladen. Berechtigungen gelten zunächst einmalig. Beim Speichern zählen Protokoll, Host und Port. Früher nur für einen Host erteilte Freigaben müssen erneut bestätigt werden.

Für Garuda und Arch richtet sich der WebKit-Hinweis nach der lokalen Pacman-Paketliste. Der Browser führt keine Systemupdates aus. Unter Debian 13, Ubuntu 24.04 und Linux Mint 22 mit `sudo apt install ./poezibrowse_0.10.4_amd64.deb` installieren. Für das allgemeine Archiv gibt es eine [Installationsanleitung](packaging/release/README.md).

---

## Dokumentation der Vorversion PoeziBrowse 0.9.2

<p align="center">
  <img src="docs/icon.png" width="128" alt="PoeziBrowse-Logo">
</p>

<h1 align="center">PoeziBrowse</h1>

<p align="center">
  <b>Ein schlanker Webbrowser für Linux, geschrieben in Rust.</b><br>
  Schlafende Tabs, eingebauter Werbe- und Trackerblocker, private Tabs und Tor-Tabs, KeePassXC-Anbindung – und keine Telemetrie.
</p>

<p align="center">
  <a href="https://github.com/poezi123/poezibrowse/releases/latest"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/poezi123/poezibrowse?label=download&color=0E9C92"></a>
  <a href="https://github.com/poezi123/poezibrowse/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/poezi123/poezibrowse/total?color=7C42DE"></a>
  <img alt="Plattform" src="https://img.shields.io/badge/platform-Linux-222222">
  <a href="LICENSE"><img alt="Lizenz" src="https://img.shields.io/badge/license-GPL--3.0-555555"></a>
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#installation">Installation</a> ·
  <a href="#funktionen">Funktionen</a> ·
  <a href="#arbeitsspeicher">Arbeitsspeicher</a> ·
  <a href="#tastenkuerzel">Tastenkürzel</a> ·
  <a href="#faq">FAQ</a> ·
  <a href="README.md">English</a>
</p>

<p align="center">
  <img src="docs/screenshots/start.png" alt="Startseite von PoeziBrowse mit Favoriten und Hintergrund" width="100%">
</p>

---

## Was ist PoeziBrowse?

Moderne Browser werden mit jeder Version größer. PoeziBrowse geht den anderen Weg: eine kleine native
GTK-Oberfläche in Rust um die WebKit-Engine (die Engine von Safari und GNOME Web). Tabs, die du gerade
nicht nutzt, schlafen ein und geben ihren Speicher frei, Tabs teilen sich Prozesse, und Werbung und
Tracker werden geblockt, bevor sie überhaupt geladen werden. Kein Konto, kein Sync-Dienst, keine
Telemetrie, nichts läuft im Hintergrund.

## Download

<a id="download"></a>

| System | Paket | |
|---|---|---|
| **Arch Linux**, Garuda, CachyOS, Manjaro, EndeavourOS | `poezibrowse-0.9.2-1-x86_64.pkg.tar.zst` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse-0.9.2-1-x86_64.pkg.tar.zst) |
| **Ubuntu 24.04+**, Debian 13, Linux Mint 22 | `poezibrowse_0.9.2_amd64.deb` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse_0.9.2_amd64.deb) |
| **Jedes andere Linux** (Fedora, openSUSE, …) | `poezibrowse-0.9.2-linux-x64.tar.gz` | [Download](https://github.com/poezi123/poezibrowse/releases/download/v0.9.2/poezibrowse-0.9.2-linux-x64.tar.gz) |

Alle Versionen und Prüfsummen (`SHA256SUMS.txt`) stehen auf der
[Release-Seite](https://github.com/poezi123/poezibrowse/releases).

**Voraussetzungen:** Linux auf x86_64 mit glibc 2.39 oder neuer, GTK 3 und WebKitGTK 4.1 (ab 2.40) –
also Ubuntu 24.04, Debian 13, Fedora 40 oder jedes aktuelle Arch-basierte System.

## Installation

<a id="installation"></a>

**Arch Linux und Ableger**

```sh
sudo pacman -U poezibrowse-0.9.2-1-x86_64.pkg.tar.zst
```

**Ubuntu, Debian, Linux Mint** – Datei doppelklicken oder:

```sh
sudo apt install ./poezibrowse_0.9.2_amd64.deb
```

**Jede andere Distribution** – zuerst WebKitGTK 4.1 über die Paketverwaltung installieren, dann (ohne Root-Rechte):

```sh
tar xzf poezibrowse-0.9.2-linux-x64.tar.gz
cd poezibrowse-0.9.2-linux-x64
./install.sh        # trägt PoeziBrowse ins Startmenü ein (~/.local)
```

**Optional:** `tor` für Tor-Tabs, `keepassxc` zum Speichern von Logins in einer KeePassXC-Datenbank,
`gst-plugin-dav1d` (Arch) für schnelle AV1-Videos. Das Brücken-Programm `lyrebird` des Tor-Projekts ist dabei.

**Download prüfen** (optional):

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Funktionen

<a id="funktionen"></a>

<p align="center">
  <img src="docs/screenshots/browse.png" alt="Surfen mit geöffnetem Verlauf" width="100%">
</p>

**Surfen**
- Tabs mit Drag & Drop, das **+** direkt neben dem letzten Tab, Mausrad wechselt die Tabs
- Favoritenleiste, Favoriten auf der Startseite, umbenennen per Rechtsklick
- Seitenleiste mit Lesezeichen, Verlauf und Downloads
- Wahlweise Vorschläge in der Adressleiste aus Favoriten und Verlauf, Suche mit DuckDuckGo, Startpage, Brave, Ecosia, Qwant oder Google
- Sitzung wiederherstellen – wiederhergestellte Tabs laden erst, wenn du sie öffnest
- Zoom mit Strg + Mausrad, Zurück/Vor mit den Daumentasten der Maus, Suchen auf der Seite, Drucken, Entwicklerwerkzeuge
- Eingebauter PDF-Betrachter (PDF.js) – PDFs öffnen sich im Tab, auch aus dem Dateimanager
- Hintergründe für die Startseite: Vorlagen oder eigenes Bild, mit Abdunkeln und Unschärfe
- Fensterleiste mit dem wandernden Höhenlinien-Muster aus [PoeziCode](https://github.com/poezi123/poezicode), Bildrate einstellbar
- Hell, Dunkel oder wie das System

**Sicherheit**
- Logins werden gemerkt, aber verschlüsselt: Cookies werden mit ChaCha20-Poly1305 gespeichert, der Schlüssel liegt im TPM-Chip deines PCs (oder im Schlüsselbund) – nie im Klartext auf der Festplatte
- Schutz vor Schad- und Phishing-Seiten mit offenen Listen (URLhaus, Phishing Filter) – ohne Google, ohne Telemetrie; wenn du einer Seite vertraust, kannst du sie trotzdem öffnen
- Warnung, wenn deiner WebKitGTK-Engine Sicherheitsupdates fehlen, mit dem passenden Update-Befehl für deine Distribution
- Drittanbieter-Cookies werden blockiert; wahlweise Cookies, Cache oder Verlauf beim Beenden löschen
- Website-Berechtigungen (Kamera, Mikrofon, Standort, Benachrichtigungen) werden pro Seite gemerkt und sind in den Einstellungen verwaltbar

**Privatsphäre**
- Werbe- und Trackerblocker (EasyList, EasyPrivacy, EasyList Germany), direkt im Content-Blocker von WebKit, wöchentlich aktualisiert; pro Seite abschaltbar über das Schild in der Adressleiste
- YouTube-Werbung wird aus den Player-Daten entfernt und übersprungen, falls doch eine durchkommt
- Private Tabs: kein Verlauf, Cookies werden beim Schließen des letzten privaten Tabs gelöscht
- Keine Telemetrie, kein Browsername im User-Agent, kein DNS-Prefetching, Intelligent Tracking Prevention an

**Tor-Tabs**

<p align="center">
  <img src="docs/screenshots/tor.png" alt="Tor-Tab mit Anzeige der Verbindung" width="100%">
</p>

- Tor-Tab über die Zwiebel in der Seitenleiste oder <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>U</kbd>; PoeziBrowse startet seinen eigenen Tor-Prozess
- Eingebaute Brücken aus dem Tor Browser (obfs4, Snowflake, meek) – Auswahl in den Einstellungen, mit Vor- und Nachteilen direkt daneben; eigene Brücken (auch webtunnel) gehen auch
- Der Zwiebel-Button zeigt die Verbindung der aktuellen Seite – Eingang, Mitte und Ausgang mit Land und IP – und holt auf Wunsch eine neue mit anderer Mitte und anderem Ausgang
- Namen werden über Tor aufgelöst; WebRTC und WebGL sind aus, die Zeitzone ist UTC; jedes Ziel bekommt eine eigene Verbindung
- Nur HTTPS: unverschlüsseltes `http://` wird umgestellt oder blockiert (außer .onion), damit Ausgangsknoten nicht mitlesen; fremde Links wie `magnet:` oder `mailto:` werden blockiert, weil das geöffnete Programm an Tor vorbeigehen würde
- Immer der strenge Fingerprinting-Schutz und ein Safari-User-Agent

**Privatsphäre**
- Schutz vor Fingerprinting (aus / Standard / streng): Canvas- und Audio-Fingerprints werden pro Sitzung verrauscht, Grafikkarte und Prozessorkerne verborgen, Global Privacy Control gesendet; streng schaltet zusätzlich WebGL, WebRTC, Gamepads und Sprachausgabe ab und nutzt UTC und Englisch
- Änderbarer User-Agent: Safari (macOS), Chrome oder Firefox (Windows) oder ein eigener – `navigator.platform` passt sich an
- Proxy für normale und private Tabs: wie im System, keiner, oder ein eigener HTTP-, HTTPS-, SOCKS4- oder SOCKS5-Proxy mit Ausnahmen
- Eigene Tor-Favoriten; gesucht wird über den Onion-Dienst von DuckDuckGo
- Links aus einem Tor-Tab bleiben in Tor-Tabs

PoeziBrowse versteckt deine IP-Adresse, aber der Tor Browser schützt deutlich besser gegen
Browser-Fingerprinting. Wenn deine Sicherheit davon abhängt, nimm den Tor Browser.

**Passwörter**
- Deine **KeePassXC-Datenbank** oder eine neue PoeziBrowse-Datenbank (ebenfalls `.kdbx`)
- Ausgefüllt wird nur nach Klick auf den Schlüssel, nur auf HTTPS-Seiten und nur auf der passenden Seite
- Fragt vor dem Speichern neuer oder geänderter Logins – und erst, wenn der Login geklappt hat; geschrieben wird von KeePassXC selbst
- Passwort-Generator von KeePassXC für Registrierungen
- Das Master-Passwort wird mit dem TPM-Chip deines PCs verschlüsselt (`systemd-creds`) und alle 7 Tage neu abgefragt – oder, wenn du willst, nur bis PoeziBrowse geschlossen wird, oder gar nicht gemerkt, sodass der Manager dauerhaft gesperrt bleibt. Im Klartext wird es nie gespeichert
- Details: [docs/passwortmanager.md](docs/passwortmanager.md)

## Arbeitsspeicher

<a id="arbeitsspeicher"></a>

Gemessen auf demselben Rechner mit frischem Profil (anteiliger Speicher aller Prozesse):

| | speedtest.net |
|---|---|
| Firefox | 654–869 MB |
| **PoeziBrowse** | **ca. 480 MB** |

Den meisten Speicher brauchen die Webseiten selbst. PoeziBrowse spart, wo es geht:

- Hintergrund-Tabs schlafen nach 10 Minuten ein und geben ihren Speicher komplett frei
- Bei Überschreitung des RAM-Budgets (Standard 1,5 GB) bleibt ein frisch verlassener Tab mindestens eine Minute wach. Ladende Seiten, beide Seiten der geteilten Ansicht und miteinander verbundene Popup-Tabs bleiben aktiv.
- Bis zu sechs Tabs derselben Website teilen sich einen Web-Prozess – ein Absturz reißt keine anderen Seiten mit
- WebKit gibt seine Caches frei, wenn PoeziBrowse im Hintergrund ist
- Filterlisten werden in einem kurzlebigen Hilfsprozess umgewandelt

## Tastenkürzel

<a id="tastenkuerzel"></a>

| Kürzel | Aktion |
|---|---|
| <kbd>Strg</kbd>+<kbd>T</kbd> / <kbd>Strg</kbd>+<kbd>W</kbd> | Neuer Tab / Tab schließen |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>T</kbd> | Geschlossenen Tab wieder öffnen |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>P</kbd> | Privater Tab |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>U</kbd> | Tor-Tab |
| <kbd>Strg</kbd>+<kbd>L</kbd> | Adressleiste |
| <kbd>Strg</kbd>+<kbd>D</kbd> | Zu den Favoriten |
| <kbd>Strg</kbd>+<kbd>H</kbd> / <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>O</kbd> / <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>Y</kbd> | Verlauf / Lesezeichen / Downloads |
| <kbd>Strg</kbd>+<kbd>F</kbd> | Auf der Seite suchen |
| <kbd>Strg</kbd>+<kbd>Tab</kbd>, <kbd>Strg</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | Tab wechseln |
| <kbd>Strg</kbd>+<kbd>Umschalt</kbd>+<kbd>Bild↑/↓</kbd> | Tab verschieben |
| <kbd>Strg</kbd>+<kbd>+</kbd> / <kbd>-</kbd> / <kbd>0</kbd> | Zoom |
| <kbd>F9</kbd> | Seitenleiste ein/aus |
| <kbd>F11</kbd> / <kbd>F12</kbd> | Vollbild / Entwicklerwerkzeuge |

## FAQ

<a id="faq"></a>

**Welche Engine ist aktiv?**

Wenn beide Engines eingebaut sind, zeigt die Leiste neben „Neu laden“ die aktive Engine an.
Die interne Startseite verwendet WebKit. Für die erste Webseite im normalen Tab gilt
**Einstellungen → Engine für neue Tabs**. Private und Tor-Tabs bleiben in WebKit.
**Menü → In anderer Engine öffnen** lässt den bisherigen Tab offen. Cookies und laufende
Anmeldungen werden nicht übertragen. Der WebKit-Werbeblocker gilt nur für WebKit.

**Was kann ich tun, wenn eine Anmeldung oder ein Captcha in WebKit hängen bleibt?**

Unter **Einstellungen → WebKit-Kompatibilität** kannst du gezielt einen Hostnamen wie
`login.example.org` eintragen. Speichere die Einstellung, starte PoeziBrowse neu und beginne
die Anmeldung auf der Startseite des Anbieters. Auf dem angegebenen HTTPS-Host entfallen die
Skripte für Fingerprinting-Schutz und Videoformate. Das kann die Wiedererkennung erleichtern.
Die Ausnahme gilt nur in normalen Tabs außerhalb des strengen Modus. Zum Rückgängigmachen
entferne den Eintrag und starte den Browser neu.

**Manche WebM-Videos spielen nicht.**
WebKitGTK 2.52 kann VP9-Videos, die direkt als WebM-Datei eingebunden sind, nicht abspielen – das
passiert auch im MiniBrowser von WebKit selbst. PoeziBrowse sagt Webseiten deshalb, dass VP9 nicht
verfügbar ist, und schaltet solche Videos auf die MP4-Fassung der Seite um, wenn es eine gibt. YouTube
ist nicht betroffen.

**Seiten stürzen ab oder laden nicht (z. B. auf CachyOS).**
Führe `poezibrowse --diagnose` aus. WebKits Web-Prozess stürzt auf Seiten mit Video oder Ton ab, wenn
GStreamer-Plugins fehlen; die Ausgabe nennt sie und den Installationsbefehl für deine Distribution
(Arch/CachyOS: `sudo pacman -S --needed gst-plugins-good gst-plugins-base gst-libav`). Abstürze landen
in `~/.cache/poezibrowse/crashes.log`.

**Ist der Tor-Modus so sicher wie der Tor Browser?**
Nein. Er versteckt deine IP-Adresse und löst Namen über Tor auf, hat aber nicht den Schutz des Tor
Browsers gegen Fingerprinting.

**Wo liegen meine Daten?**
`~/.local/share/poezibrowse` (Verlauf, Favoriten, Sitzung, Webseiten-Daten) und
`~/.config/poezibrowse/config.toml` (Einstellungen). Beides ist nur für deinen Benutzer lesbar.

**Wie baue ich PoeziBrowse selbst?**

```sh
sudo pacman -S rust webkit2gtk-4.1 gtk3 sqlite      # Arch
cargo build --release
./target/release/poezibrowse
```

## Lizenz

<a id="lizenz"></a>

PoeziBrowse ist freie Software unter der [GNU General Public License v3.0 oder neuer](LICENSE).
