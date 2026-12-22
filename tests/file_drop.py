"""End-to-end WebKit file tests on an isolated X display.

Requires xdotool and a Python interpreter with GTK 3 / PyGObject.
Use --large for three synthetic Linux packages. All traffic stays on loopback.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time

from navigation_smoke import xdo


def drag_source(files):
    import gi
    gi.require_version("Gtk", "3.0")
    gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, Gtk
    window = Gtk.Window(title="PoeziBrowse test source")
    window.move(15, 370)
    window.set_default_size(172, 135)
    box = Gtk.EventBox()
    box.add(Gtk.Label(label="Files"))
    window.add(box)
    box.drag_source_set(Gdk.ModifierType.BUTTON1_MASK,
                        [Gtk.TargetEntry.new("text/uri-list", 0, 1)], Gdk.DragAction.COPY)
    box.connect("drag-data-get", lambda w, ctx, data, info, ts: data.set_uris([p.as_uri() for p in files]))
    window.show_all()
    Gtk.main()


PAGE = b"""<!DOCTYPE html><meta charset="utf-8"><title>Upload fixture</title>
<style>input{position:fixed;top:10px;left:8px;width:95%;height:100px}
#zone{position:fixed;inset:140px 0 0;background:#ccddee}</style>
<input id="picker" type=file multiple>
<div id="zone" contenteditable>Drop here</div>
<script>
const picker = document.getElementById('picker');
picker.onchange = e => send([...e.target.files], 'input');
for (const k of ["dragenter","dragover","drop"]) window.addEventListener(k,e=>{
  if (!Array.from(e.dataTransfer.types).includes("Files")) return;
  e.preventDefault();
  if (k === 'drop') {
    const items = Array.from(e.dataTransfer.items).filter(i=>i.kind==='file');
    if (items.length !== e.dataTransfer.files.length) throw Error('missing items');
    send([...e.dataTransfer.files], 'drop');
  }
});
setInterval(async()=>{if((await (await fetch('/switch')).text())==='yes') location.replace('/next');},250);
async function send(files, how) {
  for (const f of files) {
    const form = new FormData();
    form.append("key","upload");
    form.append("file",f);
    await new Promise((ok,fail)=>{
      const xhr=new XMLHttpRequest();
      xhr.open('POST','http://127.0.0.1:OTHER/upload');
      xhr.upload.onprogress = () => {};
      xhr.onerror=fail;
      xhr.onload=()=>xhr.status===201 ? ok() : fail();
      xhr.send(form);
    });
  }
  document.title=how+' complete '+files.length;
}
</script>"""


class Receiver(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, code, body=b""):
        self.send_response(code)
        self.send_header("Content-Type", "text/html; charset=UTF-8")
        self.send_header("Access-Control-Allow-Origin", self.server.origin)
        self.send_header("Access-Control-Allow-Methods", "POST,OPTIONS")
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/switch":
            self.reply(200, b"yes" if self.server.switch.is_set() else b"no")
        elif self.path == "/next":
            self.reply(200, b"<title>Next document</title>")
        else:
            self.reply(200, self.server.page)

    def do_OPTIONS(self):
        self.reply(204)

    def do_POST(self):
        # The fixture always sends a form with a key field and a single file.
        size = int(self.headers["Content-Length"])
        boundary = self.headers["Content-Type"].split("boundary=")[1].strip('"').encode()
        first = self.rfile.read(min(size, 4096))
        offset = first.index(b"\r\n\r\n", first.index(b'filename="')) + 4
        trailer = b"\r\n--" + boundary + b"--\r\n"
        pending = size - len(first)
        data = first[offset:]
        digest = hashlib.sha256()
        while pending:
            block = self.rfile.read(min(pending, 1024 * 1024))
            if not block:
                raise IOError("upload ended early")
            pending -= len(block)
            data += block
            digest.update(data[:-len(trailer)])
            data = data[-len(trailer):]
        assert data.endswith(trailer)
        digest.update(data[:-len(trailer)])
        self.server.seen.append((size - offset - len(trailer), digest.hexdigest()))
        self.reply(201)


def wait_for(test, label, timeout=12):
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        result = test()
        if result:
            return result
        time.sleep(.1)
    raise AssertionError("Timed out waiting for " + label)


def drag(source, dst_x=730, dst_y=450):
    xdo("windowraise", source)
    xdo("mousemove", "--window", source, "70", "50", "mousedown", "1")
    try:
        for i in range(1, 23):
            xdo("mousemove", str(85+(dst_x-85)*i//22), str(420+(dst_y-420)*i//22))
            time.sleep(.035)
        time.sleep(.24)
    finally:
        xdo("mouseup", "1")


def exercise(browser, site, receiver, files, home, env):
    def window(name):
        return xdo("search", "--onlyvisible", "--name", name).splitlines()

    browser_window = wait_for(lambda: window("Upload fixture"), "browser")[0]
    xdo("windowfocus", browser_window)
    time.sleep(.55)
    expected = []
    for path in files:
        with path.open("rb") as stream:
            expected.append((path.stat().st_size, hashlib.file_digest(stream, "sha256").hexdigest()))
    args = [sys.executable, __file__, "--source", *map(str, files)]
    with subprocess.Popen(args, env=env) as external:
        try:
            source = wait_for(lambda: window("PoeziBrowse test source"), "file manager")[0]
            for action in ("cancel", "drop", "input", "navigate"):
                xdo("windowfocus", browser_window)
                drag(source, dst_y=174 if action == "input" else 450)
                dialog = wait_for(lambda: window("Dateien übergeben"), "native confirmation")[0]
                xdo("windowfocus", dialog)
                if action == "cancel":
                    xdo("key", "Escape")
                elif action == "navigate":
                    site.switch.set()
                    wait_for(lambda: window("Next document"), "navigation")
                else:
                    geom = dict(row.split("=") for row in xdo("getwindowgeometry", "--shell", dialog).splitlines())
                    xdo("mousemove", "--window", dialog, str(int(geom["WIDTH"])-65), str(int(geom["HEIGHT"])-16), "click", "1")
                    wait_for(lambda: window(f"{action} complete {len(files)}"), action, timeout=65)
                wait_for(lambda: not window("Dateien übergeben"), "dialog closure")
                time.sleep(.35)
                assert receiver.seen == (expected if action in ("drop", "input") else []), (action, receiver.seen)
                print(action, "OK", [s for s, _ in receiver.seen], flush=True)
                receiver.seen.clear()
                assert browser.poll() is None
                assert not list((home / "Downloads").iterdir()), "a drop started a download"
        finally:
            external.terminate()
            external.wait(timeout=8)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", nargs="?", type=Path)
    parser.add_argument("--large", action="store_true")
    parser.add_argument("--source", nargs="+", type=Path)
    options = parser.parse_args()
    if options.source:
        return drag_source(options.source)
    with tempfile.TemporaryDirectory() as h, ThreadingHTTPServer(("127.0.0.1", 0), Receiver) as site, \
            ThreadingHTTPServer(("127.0.0.1", 0), Receiver) as receiver:
        site.switch = threading.Event()
        receiver.seen = []
        site.origin = receiver.origin = f"http://127.0.0.1:{site.server_port}"
        site.page = PAGE.replace(b"OTHER", str(receiver.server_port).encode())
        for server in (site, receiver):
            threading.Thread(target=server.serve_forever, daemon=True).start()
        home = Path(h)
        (home / "Downloads").mkdir()
        files = []
        if options.large:
            for n, ext in [(143,"pkg.tar.zst"), (136,"deb"), (158,"tar.gz")]:
                path = home / f"package-{n}.{ext}"
                with path.open("wb") as stream:
                    for i in range(n):
                        stream.write(bytes([i]) * (1024*1024))
                files.append(path)
        else:
            files = [home / "sample 1.txt", home / "Datei ü.png"]
            files[0].write_text("PoeziBrowse upload test")
            files[1].write_bytes((Path(__file__).resolve().parents[1] / "assets/poezibrowse.png").read_bytes())
        cfg = home / "config/poezibrowse"
        cfg.mkdir(parents=True)
        (cfg/"config.toml").write_text("""
engine="webkit"
restore_session=false
hardware_acceleration=false
block_ads=false
malware_protection=false
webkit_update_check=false
ignore_media_warning=true
password_manager="off"
remember_logins=false
prewarm=false
""")
        env = dict(os.environ, HOME=h, XDG_CONFIG_HOME=h+'/config', XDG_CACHE_HOME=h+'/cache', XDG_DATA_HOME=h+'/data',
                   NO_PROXY='localhost,127.0.0.1', no_proxy='localhost,127.0.0.1', GSETTINGS_BACKEND="memory")
        with subprocess.Popen([str(options.binary.resolve()), site.origin + "/"], env=env) as browser:
            try:
                exercise(browser, site, receiver, files, home, env)
            finally:
                browser.terminate()
                browser.wait(timeout=12)
                for server in (site, receiver):
                    server.shutdown()
            assert browser.returncode == 0


if __name__ == "__main__":
    main()
