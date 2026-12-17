"""Verify that the exported binary loads host settings at runtime."""
import os
from pathlib import Path
import subprocess
import tempfile

from smoke import read

with tempfile.TemporaryDirectory() as tmp:
    app = Path(tmp)
    (app / "app/routes").mkdir(parents=True)
    (app / "app/routes/page.zidren").write_text("<main>Environment test</main>")
    (app / "zidren.toml").write_text('name="Env"')
    (app / ".env.production").write_text("PORT=invalid")
    subprocess.run(["zidren", "deploy", "--docker"], cwd=app, check=True)
    workspace = app / "dist/docker"
    assert not (workspace / ".env.production").exists()
    target = Path(os.environ.get("CARGO_TARGET_DIR", workspace / "target")).resolve()
    subprocess.run(["cargo", "build", "--locked", "--quiet", "--target-dir", target],
                   cwd=workspace, check=True)
    binary = target / "debug" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
    env = dict(os.environ, HOST="127.0.0.1")
    env.pop("PORT", None)
    failed = subprocess.run([binary], cwd=app, env=env, timeout=10, capture_output=True)
    assert failed.returncode and b"InvalidDigit" in failed.stderr, failed.stderr
    (app / ".env.production").write_text("PORT=0")
    process = subprocess.Popen([binary], cwd=app, env=env, stdout=subprocess.PIPE, text=True)
    try:
        for line in process.stdout:
            if "listening on" in line:
                port = int(line.strip().rsplit(":", 1)[1])
                read(port, "/", contains=b"Environment test")
                break
        else:
            raise RuntimeError("Standalone app failed to start")
    finally:
        process.terminate()
        process.wait(timeout=10)
