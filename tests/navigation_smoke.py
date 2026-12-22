"""Run in an isolated X display with xdotool and a fresh D-Bus session.

xvfb-run -a dbus-run-session -- python3 tests/navigation_smoke.py target/debug/poezibrowse webkit
Repeat with chromium for a binary built with --features cef.
"""

import argparse
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import subprocess
import tempfile
import threading
import time


class Site(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def reply(self, body="", redirect=None):
        data = body.encode()
        self.send_response(303 if redirect else 200)
        if redirect:
            self.send_header("Location", redirect)
        self.send_header("Content-Type", "text/html; charset=utf-8")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path == "/":
            self.server.agent = self.headers.get("User-Agent", "")
            self.reply("""<title>Navigation test</title>
                <form method=post action=/step>
                <input name=field value=sample autofocus onfocus="fetch('/focused')"><button>Continue</button>
                </form><iframe src=/frame></iframe>""")
        elif self.path == "/local":
            self.reply("""<title>Local page</title>
                <script>setTimeout(() => window.close(), 100)</script>""")
        elif self.path == "/listen?source=copy":
            self.server.listen_host = self.headers.get("Host")
            self.reply("<title>Listen address opened</title>")
        elif self.path == "/frame":
            self.reply("<title>Frame</title>Embedded content")
        elif self.path == "/done":
            self.reply("""<title>Loading parent</title>
                <style>button {position:fixed;inset:0;width:100%;height:100%}</style>
                <form action=/popup target=TestPopup method=post>
                <input type=hidden name=field value=popup><button>Open window</button></form>
                <script>
                window.onmessage = event => {
                    if (event.origin === location.origin && event.data === 'done')
                        document.title = 'Returned to parent';
                };
                requestAnimationFrame(() => requestAnimationFrame(() => document.title = 'Parent ready'));
                </script>""")
        else:
            self.reply()
        self.server.requests.append(("GET", self.path))

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"])).decode()
        self.server.requests.append(("POST", self.path, body))
        if self.path == "/step":
            self.reply(redirect="/done")
        elif self.path == "/popup":
            self.reply("""<title>Popup</title><script>
                window.opener.postMessage('done', location.origin);
                setTimeout(() => window.close(), 250);
                </script>""")
        else:
            self.send_error(404)


def xdo(*args):
    return subprocess.run(["xdotool", *args], stdout=subprocess.PIPE, text=True, check=False).stdout.strip()


def exercise(browser, site, expected_engine, direct):
    def wait_for(predicate, what):
        end = time.monotonic() + 15
        while time.monotonic() < end and browser.poll() is None:
            result = predicate()
            if result:
                return result
            time.sleep(0.1)
        raise AssertionError(f"Expected {what}, process status {browser.poll()}, requests {site.requests}")

    window = wait_for(lambda: xdo("search", "--onlyvisible", "--pid", str(browser.pid), "--class", "[Pp]oezi"),
                      "browser window").splitlines()[0]
    time.sleep(0.8)
    xdo("windowfocus", window)
    if not direct:
        xdo("key", "ctrl+l")
        xdo("type", f"http://127.0.0.1:{site.server_port}/")
        xdo("key", "Return")
    wait_for(lambda: ("GET", "/frame") in site.requests, "frame load after navigation")
    assert site.agent and ("Chrome/" in site.agent) == (expected_engine == "chromium"), site.agent
    wait_for(lambda: "Navigation test" in xdo("getwindowname", window), "top-level title")
    wait_for(lambda: ("GET", "/focused") in site.requests, "form field focus")
    xdo("key", "Return")
    wait_for(lambda: "Parent ready" in xdo("getwindowname", window), "redirect after Enter")
    xdo("mousemove", "--window", window, "350", "350", "click", "1")
    wait_for(lambda: "Returned to parent" in xdo("getwindowname", window), "popup reply and close")
    assert [r for r in site.requests if r[1] in ("/step", "/done", "/popup")] == [
        ("POST", "/step", "field=sample"), ("GET", "/done"), ("POST", "/popup", "field=popup")
    ], site.requests
    xdo("key", "ctrl+t")
    time.sleep(0.35)
    xdo("key", "ctrl+l")
    xdo("type", f"localhost:{site.server_port}/local")
    xdo("key", "Return")
    wait_for(lambda: ("GET", "/local") in site.requests, "manual localhost navigation")
    time.sleep(0.65)
    assert "Local page" in xdo("getwindowname", window), "a normal tab must stay open"
    xdo("key", "ctrl+l")
    xdo("type", f"0.0.0.0:{site.server_port}/listen?source=copy")
    xdo("key", "Return")
    wait_for(lambda: "Listen address opened" in xdo("getwindowname", window), "typed listen address")
    assert site.listen_host == f"127.0.0.1:{site.server_port}"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("engine", choices=("webkit", "chromium"))
    parser.add_argument("--direct", action="store_true", help="open a URL on launch and check initial keyboard focus")
    parser.add_argument("--expect-webkit-fallback", action="store_true", help="for systems without Unix sockets or sandbox support")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as home, ThreadingHTTPServer(("127.0.0.1", 0), Site) as site:
        site.requests = []
        site.agent = ""
        threading.Thread(target=site.serve_forever, daemon=True).start()
        config = Path(home, "config", "poezibrowse")
        config.mkdir(parents=True)
        (config / "config.toml").write_text(f"""
engine = "{args.engine}"
https_only = true
restore_session = false
hardware_acceleration = false
block_ads = false
malware_protection = false
webkit_update_check = false
ignore_media_warning = true
password_manager = "off"
remember_logins = false
prewarm = false
""")
        env = dict(os.environ, XDG_CONFIG_HOME=f"{home}/config", XDG_CACHE_HOME=f"{home}/cache",
                   XDG_DATA_HOME=f"{home}/data", HOME=home, NO_PROXY="localhost,127.0.0.1", no_proxy="localhost,127.0.0.1")
        command = [str(args.binary.resolve())]
        if args.direct:
            command.append(f"http://127.0.0.1:{site.server_port}/")
        with tempfile.TemporaryFile() as errors, subprocess.Popen(command, env=env, stderr=errors) as browser:
            try:
                exercise(browser, site, "webkit" if args.expect_webkit_fallback else args.engine, args.direct)
            finally:
                browser.terminate()
                try:
                    browser.wait(timeout=8)
                except subprocess.TimeoutExpired:
                    browser.kill()
                    browser.wait()
                site.shutdown()
                errors.seek(0)
                diagnostics = errors.read().decode(errors="replace")
                if diagnostics:
                    print(diagnostics)
            assert browser.returncode == 0, browser.returncode
            if args.expect_webkit_fallback:
                assert "Chromium unavailable (Unix socket:" in diagnostics or "Chromium sandbox prerequisites unavailable" in diagnostics, "Chromium was never selected"
    print("WebKit fallback passed" if args.expect_webkit_fallback else f"{args.engine} navigation passed")


if __name__ == "__main__":
    main()
