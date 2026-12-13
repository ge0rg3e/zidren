"""Exercise an installed Zidren CLI using only the Python standard library."""

import gzip
import os
import re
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
    version = subprocess.check_output(["zidren", "--version"], text=True).strip().split()[-1]
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp)
        app = base / "demo"
        subprocess.run(["zidren", "new", "demo"], cwd=base, check=True)
        # Exercise the native-only build path, including runtime-free static pages.
        with (app / "zidren.toml").open("a") as config:
            config.write("\nnavigation = false\n")
        subprocess.run(["zidren", "check"], cwd=app, check=True)
        (app / "public/test.js").write_text("function shared() { /* removed */ return 'a  b'; }")
        (app / "public/test.css").write_text("a { color: red; }")
        page = app / "app/routes/page.zidren"
        source = page.read_bytes()
        with serve(["zidren", "dev", "--port", "0"], app) as port:
            expected = snapshot(port)
            assert f"ZIDREN / V{version}".encode() in expected[0]
            assert b".counter[" not in expected[0]
            assert b".counter[" in read(port, "/pricing")
            page.write_text("<p>{oops}</p>", encoding="utf-8")
            read(port, "/", 500, b"page.zidren:1:5")
            page.write_text("<p>Updated</p>", encoding="utf-8")
            read(port, "/", contains=b"Updated")
            page.write_bytes(source)
            read(port, "/", contains=b"Hello, Zidren")
        for name in ("alpha", "beta", "relative", "failed"):
            folder = app / "app/routes" / name
            folder.mkdir()
            source = "<main>Shared</main>"
            if name == "relative":
                source += "<style>main { background: url(../image.svg) }</style>"
            elif name == "failed":
                source = "{1/0}<style>.broken { color:red }</style>"
            (folder / "page.zidren").write_text(source)
        (app / "app/routes/500.zidren").write_text(
            "<main>Oops</main><style>.failure { color:red }</style>"
        )
        subprocess.run(["zidren", "build"], cwd=app, check=True)
        manifest = (app / ".zidren/build/Cargo.toml").read_text(encoding="utf-8")
        assert f'[workspace.package]\nversion = "{version}"' in manifest
        isolated = base / "standalone"
        isolated.mkdir()
        name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
        shutil.copy2(app / "dist" / name, isolated / name)
        with serve([isolated / name], isolated) as port:
            pages = snapshot(port)
            for before, after in zip(expected[:-1], pages[:-1]):
                def content(html):
                    body = re.sub(rb'<script type="module">.*?</script>', b"", html, flags=re.S)
                    return re.sub(rb">\s+<", b"> <", body.split(b"<body>")[1].strip())
                assert content(before) == content(after)
            assert pages[-1] == expected[-1]
            assert b"<script" not in pages[0]
            assert b"/_zidren/events" in expected[0]
            assert b"/_zidren/events" not in read(port, "/pricing")
            read(port, "/_zidren/events", 404)
            pricing = read(port, "/pricing", contains=b"import{mount as m}")
            def stylesheet(html):
                return re.search(rb'href="(/_zidren/stylesheet-[a-f0-9]+\.css)"', html)[1].decode()

            assert stylesheet(read(port, "/alpha")) == stylesheet(read(port, "/beta"))
            assert stylesheet(pages[1]) == stylesheet(pages[2])
            assert stylesheet(pages[0]) != stylesheet(pricing)
            assert b".counter[" in read(port, stylesheet(pricing))
            assert b".counter[" not in read(port, stylesheet(pages[0]))
            assert b"padding:80px 0" in read(port, stylesheet(pages[3]))
            failed = read(port, "/failed", 500, b"Oops")
            error_css = read(port, stylesheet(failed))
            assert b".failure[" in error_css and b".broken[" not in error_css
            relative = read(port, "/relative")
            assert b"<style>" in relative and b"../image.svg" in relative
            assets = re.findall(rb'"/_zidren/[^"]+"', pricing)
            assert len(assets) == 2
            for path in assets:
                conn = HTTPConnection("127.0.0.1", port, timeout=5)
                conn.request("GET", path[1:-1].decode())
                response = conn.getresponse()
                code = response.read()
                assert response.status == 200 and "immutable" in response.getheader("Cache-Control")
                assert b"\n  " not in code and b"X-Zidren-Action" not in code
                assert response.getheader("Vary") == "Accept-Encoding"
                for accept, compressed in [("br, gzip", True), ("gzip;q=0", False)]:
                    conn.request("GET", path[1:-1].decode(), headers={"Accept-Encoding": accept})
                    response = conn.getresponse()
                    payload = response.read()
                    if compressed:
                        assert response.getheader("Content-Encoding") == "gzip"
                        assert len(payload) < len(code) and gzip.decompress(payload) == code
                    else:
                        assert response.getheader("Content-Encoding") is None and payload == code
                conn.close()
            js = read(port, "/test.js", contains=b"shared")
            assert b"removed" not in js and b"a  b" in js
            assert read(port, "/test.css") == b"a{color:red}"
        print("Scaffold, live compilation, recovery and standalone SSR passed.")


if __name__ == "__main__":
    main()
