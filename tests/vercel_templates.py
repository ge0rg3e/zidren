"""Exercise the Vercel renderer on the host without an account or an upload."""
import hashlib
import http.client
import json
import os
from pathlib import Path
import shutil
import socket
import subprocess
import tempfile
import time


def request(binary, path):
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    process = subprocess.Popen(
        [binary], cwd=binary.parent,
        env=dict(os.environ, VERCEL_DEV="1", VERCEL_DEV_PORT=str(port)),
    )
    try:
        for _ in range(100):
            try:
                conn = http.client.HTTPConnection("127.0.0.1", port, timeout=5)
                conn.request("GET", path)
                response = conn.getresponse()
                body = response.read().decode()
                assert response.status == 200, (response.status, body)
                return body
            except ConnectionRefusedError:
                time.sleep(0.05)
        raise TimeoutError("Vercel runtime did not start")
    finally:
        process.terminate()
        process.wait()


def exercise(root):
    cli = shutil.which(os.environ.get("ZIDREN_BIN", "zidren"))
    assert cli, "Build the CLI and set ZIDREN_BIN to its location"
    routes = root / "app/routes"
    profile = routes / "user/[id]/page.zidren"
    api = routes / "api/status/api.rs"
    card = root / "app/components/Card.zidren"
    for file in [profile, api, card]:
        file.parent.mkdir(parents=True)
    (root / "zidren.toml").write_text("name='Profiles'\n")
    (routes / "page.zidren").write_text("<p>Original</p>")
    card.write_text("<strong>Card one</strong>")
    api.write_text('use zidren_actions::{Context,Data,Result,json}; pub fn get(_: &Context) -> Result<Data> { Ok(json!(1)) }')
    profile.write_text("<h1>{params.id}</h1><Card />")
    cache = root / "cache"
    cache.mkdir()
    (cache / ".vc-config.json").write_text('{"runtime":"executable","handler":"executable"}')
    binary = cache / "executable"
    output = root / "dist/vercel-prebuilt/.vercel/output"
    source = root / ".zidren/vercel-build/source"

    def package():
        subprocess.run([cli, "deploy", "--target", "vercel", "--prebuilt"],
                       cwd=root, env=dict(os.environ, ZIDREN_CACHED_FUNCTION=str(cache)), check=True)

    def build(project=source):
        result = subprocess.run(["cargo", "build", "--bin", "index", "--message-format=json"],
                                cwd=project, stdout=subprocess.PIPE, text=True, check=True)
        for msg in map(json.loads, result.stdout.splitlines()):
            if msg.get("executable") and msg["target"]["name"] == "index":
                return Path(msg["executable"]), msg["fresh"]
        raise AssertionError("Missing Cargo artifact")

    # Build the generated server for the local host, then exercise the same
    # cached packaging path as the action without cross-compiling for Linux.
    subprocess.run([cli, "deploy", "--target", "vercel"], cwd=root, check=True)
    shutil.copytree(root / "dist/vercel", source, ignore=shutil.ignore_patterns("public"))
    host, _ = build()
    shutil.copy2(host, binary)
    original = hashlib.sha256(binary.read_bytes()).digest()
    function = output / "functions/api.func"
    for path, content, url, expected in [
        (routes / "page.zidren", "<p>Updated</p>", "/", "Updated"),
        (root / "app/global.css", "h1{color:purple}", "/user/42", "color:"),
        (card, "<strong>Card two</strong>", "/user/42", "Card two"),
        (profile, "<h1>New {params.id} {query.tab}</h1><Card />", "/user/42?tab=test", "New 42 test"),
        (routes / "team/[id]/page.zidren", "<p>Team {params.id}</p>", "/team/93", "Team 93"),
    ]:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
        package()
        assert build()[1], f"Cargo recompiled after changing {path}"
        assert hashlib.sha256((function / "executable").read_bytes()).digest() == original
        if url == "/":
            html = (output / "static/index.html").read_text(encoding="utf-8")
        else:
            executable = function / ("probe.exe" if os.name == "nt" else "executable")
            if os.name == "nt":
                shutil.copy2(function / "executable", executable)
            html = request(executable, url)
        assert expected in html, html
        print("Reused executable:", path.relative_to(root))
    assert "^/team/[^/]+/?$" in (output / "config.json").read_text()
    assert not (output / "static/zidren-templates.json").exists()
    api.write_text(api.read_text().replace("json!(1)", "json!(2)"))
    subprocess.run([cli, "deploy", "--target", "vercel"], cwd=root, check=True)
    shutil.copy2(root / "dist/vercel/app/routes/api/status/api.rs", source / "app/routes/api/status/api.rs")
    assert not build()[1], "Rust API edit failed to invalidate Cargo"
    print("Rebuilt executable after API edit")
    with (source / "Cargo.toml").open("a") as manifest:
        manifest.write('\nform_urlencoded = "1"\n')
    assert not build()[1], "Cargo dependency edit failed to invalidate Cargo"
    print("Rebuilt executable after dependency edit")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as folder:
        exercise(Path(folder))
