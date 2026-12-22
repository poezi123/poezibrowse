"""Run under Xvfb with xdotool. Simulate an unavailable Tor process, with no external service."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import time
from http.server import ThreadingHTTPServer

from navigation_smoke import Site, xdo


def main():
    with tempfile.TemporaryDirectory() as home, ThreadingHTTPServer(("127.0.0.1", 0), Site) as site:
        root = Path(home)
        site.requests = []
        threading.Thread(target=site.serve_forever, daemon=True).start()
        fixture = root / "tor"
        fixture.write_text("#!/bin/sh\nexit 1\n")
        fixture.chmod(0o700)
        profile = root / "config/poezibrowse"
        profile.mkdir(parents=True)
        (profile / "config.toml").write_text("""
engine="webkit"
hardware_acceleration=false
block_ads=false
malware_protection=false
restore_session=true
ignore_media_warning=true
webkit_update_check=false
password_manager=""
remember_logins=true
""")
        data = root / "data/poezibrowse"
        data.mkdir(parents=True)
        session = data / "session.json"
        session.write_text('{"windows":[]}')
        env = dict(os.environ, HOME=home, XDG_CONFIG_HOME=f"{home}/config", XDG_DATA_HOME=f"{home}/data",
                   XDG_CACHE_HOME=f"{home}/cache", PATH=f"{home}:{os.environ['PATH']}")
        command = [str(Path(sys.argv[1]).resolve()), "--tor"]
        if "--direct" in sys.argv:
            command.append(f"http://127.0.0.1:{site.server_port}/local")
        with subprocess.Popen(command, env=env) as browser:
            try:
                for _ in range(120):
                    ids = xdo("search", "--onlyvisible", "--pid", str(browser.pid), "--class", "[Pp]oezi")
                    if ids and "(Tor)" in xdo("getwindowname", ids.splitlines()[0]):
                        break
                    time.sleep(0.1)
                else:
                    raise AssertionError("No Tor window")
                window = ids.splitlines()[0]
                xdo("windowfocus", window)
                time.sleep(0.9)
                assert not xdo("search", "--all", "--onlyvisible", "--pid", str(browser.pid), "--name", "Passwortmanager")
                for target in [f"http://localhost:{site.server_port}/local", f"0.0.0.0:{site.server_port}/local",
                               f"[::]:{site.server_port}/local", "poezi://settings", "poezi://history"]:
                    xdo("key", "ctrl+l")
                    xdo("type", target)
                    xdo("key", "Return")
                    time.sleep(0.5)
                    assert "Tor – PoeziBrowse (Tor)" in xdo("getwindowname", window), target
                xdo("key", "ctrl+t")
                time.sleep(0.6)
                assert "(Tor)" in xdo("getwindowname", window)
                assert not site.requests, site.requests
                assert not (root / "data/poezibrowse/passwords").exists()
            finally:
                browser.terminate()
                browser.wait(timeout=12)
                site.shutdown()
            assert browser.returncode == 0
            assert session.read_text() == '{"windows":[]}'
    print("Offline Tor mode passed")


if __name__ == "__main__":
    main()
