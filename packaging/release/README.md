# PoeziBrowse 0.10.4 · Linux x86_64

## Deutsch

Für Distributionen mit glibc ab 2.39. Installiere über die Paketverwaltung
WebKitGTK 4.1 (ab 2.40), GTK 3, VTE 2.91 für GTK 3, SQLite, libsoup 3,
NSS, ALSA, CUPS, Mesa, GLib Networking, GStreamer (Base, Good und libav),
Bubblewrap und xdg-dbus-proxy. CEF und Lyrebird sind enthalten.
Wenn eine Bibliothek fehlt, zeigt der erste Befehl ihren Namen.

Im entpackten Verzeichnis ohne sudo ausführen.

```sh
./usr/bin/poezibrowse --version
./install.sh
"$HOME/.local/bin/poezibrowse"
```

Alternativ direkt mit `./usr/bin/poezibrowse` starten. Den Ordner
zusammenlassen. Der Browser nutzt das normale PoeziBrowse-Profil.
Zum Entfernen der Installation unter `~/.local` im entpackten Verzeichnis
`./uninstall.sh` ausführen. Die persönlichen Daten bleiben erhalten.

Halte vor dem Update dein KeePass-Master-Passwort bereit. Die Option
für sieben Tage erfordert TPM 2.0 und eine funktionierende benutzergebundene
Speicherung mit systemd-creds. Für Tor-Tabs wird Tor benötigt, für das
Schreiben in die KDBX-Datei KeePassXC. Der Quellcode liegt im Archiv unter
`usr/share/doc/poezibrowse/Quellcode.tar.gz`.

## English

Use a glibc 2.39+ x86_64 system with WebKitGTK 4.1 (2.40+), GTK 3,
VTE 2.91 for GTK 3, SQLite, libsoup 3, NSS, ALSA, CUPS, Mesa, GLib Networking,
GStreamer (Base, Good and libav), Bubblewrap and xdg-dbus-proxy.
CEF and Lyrebird are included. Install missing libraries with your
distribution's package manager.

Run `./usr/bin/poezibrowse` directly from the extracted directory, or run
`./install.sh` as your regular user to install under `~/.local`. Run
`./uninstall.sh` from the extracted directory to remove the installed
files. Both scripts honor the same optional absolute `PREFIX`. Your
existing PoeziBrowse profile is used in both cases and survives removal.

Have your KeePass master password ready. Seven-day storage requires
TPM 2.0 and working user-bound systemd-creds support. Install Tor for
Tor tabs and KeePassXC to write KDBX entries.
