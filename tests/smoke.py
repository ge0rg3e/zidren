"""Exercise an installed Zidren CLI using only the Python standard library."""

import os
import shutil
import subprocess
import tempfile
import time
from contextlib import contextmanager
from http.client import HTTPConnection
from pathlib import Path


@contextmanager
def serve(command, cwd):
    process = subprocess.Popen(
        command, cwd=cwd,
        env={**os.environ, "HOST": "127.0.0.1", "PORT": "0"},
        stdout=subprocess.PIPE, text=True, encoding="utf-8"
    )
    try:
        for line in process.stdout:
            if "listening on" in line:
                yield int(line.strip().rsplit(":", 1)[1])
                break
        else:
            raise RuntimeError(f"Server failed to start: {command}")
    finally:
        process.terminate()
        process.wait(timeout=10)


def read(port, path, status=200, contains=b""):
    deadline = time.monotonic() + 8
    while True:
        conn = HTTPConnection("127.0.0.1", port, timeout=5)
        conn.request("GET", path)
        response = conn.getresponse()
        data = response.read()
        conn.close()
        if response.status == status and contains in data:
            return data
        if time.monotonic() >= deadline:
            raise AssertionError((path, response.status, data[-400:]))
        time.sleep(0.1)


def snapshot(port):
    return [
        read(port, "/", contains=b"Hello, Zidren"),
        read(port, "/guide/cli", contains=b"zidren build"),
        read(port, "/guide/%3Ctest%3E", contains=b"&lt;test&gt;"),
        read(port, "/missing", 404, b"This page does not exist"),
        read(port, "/zidren.svg", contains=b"<svg"),
    ]


def main():
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        app = base / "demo"
        subprocess.run(["zidren", "new", "demo"], cwd=base, check=True)
        subprocess.run(["zidren", "check"], cwd=app, check=True)
        page = app / "app/routes/page.zidren"
        source = page.read_bytes()
        with serve(["zidren", "dev", "--port", "0"], app) as port:
            expected = snapshot(port)
            page.write_text("<p>{oops}</p>", encoding="utf-8")
            read(port, "/", 500, b"page.zidren:1:5")
            page.write_text("<p>Updated</p>", encoding="utf-8")
            read(port, "/", contains=b"Updated")
            page.write_bytes(source)
            read(port, "/", contains=b"Hello, Zidren")
        subprocess.run(["zidren", "build"], cwd=app, check=True)
        isolated = base / "standalone"
        isolated.mkdir()
        name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
        shutil.copy2(app / "dist" / name, isolated / name)
        with serve([isolated / name], isolated) as port:
            assert snapshot(port) == expected
        print("Scaffold, live compilation, recovery and standalone SSR passed.")


if __name__ == "__main__":
    main()
