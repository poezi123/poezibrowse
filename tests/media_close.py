"""Close a playing WebKit tab and check playback stops while its sibling stays alive.

Run on a fresh X display with xdotool and the GStreamer WAV plugin.
"""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import io
import math
import os
from pathlib import Path
import struct
import subprocess
import sys
import tempfile
import threading
import time
import wave

from navigation_smoke import xdo


def tone():
    buf = io.BytesIO()
    with wave.open(buf, "wb") as track:
        track.setparams((1, 2, 16000, 0, "NONE", ""))
        track.writeframes(b"".join(struct.pack("<h", int(70 * math.sin(i * math.pi / 20))) for i in range(16000 * 12)))
    return buf.getvalue()


class Site(BaseHTTPRequestHandler):
    sound = tone()

    def log_message(self, *_):
        pass

    def do_GET(self):
        mime = "text/html"
        if self.path == "/":
            data = b"""<title>Sibling ready</title>
            <script>setInterval(()=>fetch('/alive'),300)</script>"""
        elif self.path == "/player":
            data = b"""<title>Click to play</title>
            <audio id="a" loop src="/tone.wav"></audio>
            <button style="position:fixed;inset:0;width:100%;height:100%" onclick="a.play()">Play</button>
            <script>
            let last = 0;
            a.ontimeupdate = () => {
                if(!a.paused && a.currentTime > last + .1) {
                    last = a.currentTime;
                    document.title = 'Playing ' + last;
                    fetch('/playing?' + last);
                }
            };
            a.onerror = () => document.title = "Playback error " + a.error.code;
            </script>"""
        elif self.path == "/tone.wav":
            data, mime = self.sound, "audio/wav"
        else:
            if self.path.startswith("/playing?"):
                self.server.progress.append(float(self.path.split("?")[1]))
            elif self.path == "/alive":
                self.server.alive += 1
            data = b""
        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def exercise(browser, site):
    def wait_for(what, test):
        for _ in range(100):
            value = test()
            if value:
                return value
            if browser.poll() is not None:
                break
            time.sleep(.1)
        raise AssertionError(f"Expected {what}, progress={site.progress}, status={browser.poll()}")

    win = wait_for("window", lambda: xdo("search", "--onlyvisible", "--pid", str(browser.pid), "--class", "[Pp]oezi")).splitlines()[0]
    title = lambda: xdo("getwindowname", win)
    wait_for("first document", lambda: "Sibling ready" in title())
    xdo("windowfocus", win)
    xdo("key", "ctrl+t")
    time.sleep(.5)
    xdo("key", "ctrl+l")
    xdo("type", f"http://127.0.0.1:{site.server_port}/player")
    xdo("key", "Return")
    wait_for("second document", lambda: "Click to play" in title())
    time.sleep(.4)
    xdo("mousemove", "--window", win, "360", "360", "click", "1")
    wait_for("advancing HTML audio", lambda: len(site.progress) >= 3)
    xdo("key", "ctrl+w")
    wait_for("other tab", lambda: "Sibling ready" in title())
    time.sleep(.4)
    before, sibling = len(site.progress), site.alive
    time.sleep(2.4)
    assert site.alive > sibling, "surviving tab stopped"
    assert len(site.progress) == before, f"audio continued after tab close: {site.progress}"
    print(f"Playback stopped after tab close. {before} playback events, sibling still active.")


def main():
    with tempfile.TemporaryDirectory() as home, ThreadingHTTPServer(("127.0.0.1", 0), Site) as site:
        site.progress, site.alive = [], 0
        threading.Thread(target=site.serve_forever, daemon=True).start()
        config = Path(home, "config", "poezibrowse")
        config.mkdir(parents=True)
        (config / "config.toml").write_text("""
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
tabs_per_process=3
""")
        env = dict(os.environ, HOME=home, XDG_CONFIG_HOME=f"{home}/config", XDG_CACHE_HOME=f"{home}/cache",
                   XDG_DATA_HOME=f"{home}/data", NO_PROXY="localhost,127.0.0.1", no_proxy="localhost,127.0.0.1")
        with subprocess.Popen([str(Path(sys.argv[1]).resolve()), f"http://127.0.0.1:{site.server_port}/"], env=env) as browser:
            try:
                exercise(browser, site)
            finally:
                browser.terminate()
                browser.wait(timeout=12)
                site.shutdown()
            assert browser.returncode == 0


if __name__ == "__main__":
    main()
