"""Linux UI benchmark. Run with xvfb-run -a dbus-run-session -- python3 tests/interaction_bench.py BINARY.

Uses synthetic local profiles. Only compare builds under the same desktop, load and settings.
"""
import argparse
import os
from pathlib import Path
import sqlite3
import statistics
import subprocess
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def xdo(*args):
    return subprocess.run(['xdotool', *args], capture_output=True, text=True).stdout.strip()


class Site(BaseHTTPRequestHandler):
    def log_message(self, *_):
        pass

    def do_GET(self):
        if self.path.startswith('/ready-'):
            self.server.received = time.monotonic()
            self.server.ready.set()
        body = b'<title>Local page</title>Ready'
        self.send_response(200)
        self.send_header('Content-Length', str(len(body)))
        self.send_header('Content-Type', 'text/html')
        self.end_headers()
        self.wfile.write(body)


def sample(binary, root, site, favorites, history):
    profile = 'poezibrowse'
    config = root/'config'/profile
    config.mkdir(parents=True)
    (config/'config.toml').write_text("""
restore_session=false
hardware_acceleration=false
block_ads=false
malware_protection=false
webkit_update_check=false
ignore_media_warning=true
password_manager="off"
remember_logins=false
proxy_mode="none"
prewarm=false
address_suggestions=true
show_favorites=true
show_sidebar=true
engine="webkit"
""")
    data = root/'data'/profile
    data.mkdir(parents=True)
    db = sqlite3.connect(data/'places.sqlite')
    db.executescript("""
        CREATE TABLE bookmarks(url TEXT PRIMARY KEY,title TEXT NOT NULL,added INTEGER NOT NULL,position INTEGER);
        CREATE TABLE history(url TEXT PRIMARY KEY,title TEXT NOT NULL,visits INTEGER NOT NULL DEFAULT 1,last_visit INTEGER NOT NULL);
    """)
    db.executemany("INSERT INTO bookmarks VALUES(?,?,?,?)", (
        (f'https://example.invalid/{i}', f'Favorite {i}', i, i) for i in range(favorites)))
    db.executemany("INSERT INTO history VALUES(?,?,?,?)", (
        (f'https://example.invalid/visited/{i}', f'Page {i}', 1, i) for i in range(history)))
    db.commit()
    db.close()
    env = dict(os.environ, HOME=str(root), XDG_DATA_HOME=str(root/'data'), XDG_CONFIG_HOME=str(root/'config'),
               XDG_CACHE_HOME=str(root/'cache'), NO_PROXY='localhost,127.0.0.1', no_proxy='localhost,127.0.0.1')
    start = time.monotonic()
    with subprocess.Popen([binary], env=env) as browser:
        try:
            while time.monotonic()-start < 30 and browser.poll() is None:
                ids = xdo('search', '--onlyvisible', '--pid', str(browser.pid), '--class', '[Pp]oezi')
                if ids and 'Neuer Tab' in xdo('getwindowname', ids.splitlines()[0]):
                    break
                time.sleep(.025)
            else:
                raise RuntimeError('No start page')
            startup = time.monotonic()-start
            xdo('windowfocus', ids.splitlines()[0])
            time.sleep(.6)
            rss = int(Path(f'/proc/{browser.pid}/status').read_text().split('VmRSS:')[1].split()[0])
            delays = []
            for n in range(4):
                site.ready.clear()
                xdo('key','ctrl+l')
                now = time.monotonic()
                xdo('type', '--delay', '2', f'http://127.0.0.1:{site.server_port}/ready-{n}')
                xdo('key','Return')
                if not site.ready.wait(12):
                    raise RuntimeError('No navigation after address input')
                if n:
                    delays.append((site.received-now)*1000)
                time.sleep(.28)
            return (round(startup*1000), round(rss/1024,1), round(statistics.median(delays)))
        finally:
            browser.terminate()
            try:
                browser.wait(timeout=8)
            except subprocess.TimeoutExpired:
                browser.kill()
                browser.wait()
            assert browser.returncode == 0, browser.returncode


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('binary', nargs='+', type=Path)
    parser.add_argument('--favorites', type=int, default=500)
    parser.add_argument('--history', type=int, default=25000)
    parser.add_argument('--runs', type=int, default=3)
    args = parser.parse_args()
    results = {b: [] for b in args.binary}
    print('Binary / start page (ms) / UI RSS (MiB) / rapid URL typing to loopback request (ms)')
    with ThreadingHTTPServer(('127.0.0.1', 0), Site) as site:
        site.ready = threading.Event()
        threading.Thread(target=site.serve_forever, daemon=True).start()
        for i in range(args.runs):
            for binary in args.binary[::(-1 if i%2 else 1)]:
                with tempfile.TemporaryDirectory() as home:
                    row = sample(binary.resolve(), Path(home), site, args.favorites, args.history)
                    print(binary, *row, flush=True)
                    results[binary].append(row)
        site.shutdown()
    for binary, rows in results.items():
        print('Median', binary, *map(statistics.median, zip(*rows)))


if __name__ == '__main__':
    main()
