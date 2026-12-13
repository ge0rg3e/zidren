"""Use the compiled books example with SQLite or an explicit disposable test database."""
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path
from urllib.parse import urlsplit
from urllib.request import urlopen

from studio import serve


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    example = Path("examples/orm")
    source = example / ".zidren/dev/target/debug" / name
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        shutil.copytree(example / "app", root / "app")
        shutil.copy2(example / "zidren.toml", root)
        binary = root / name
        shutil.copy2(source, binary)
        env = dict(os.environ, ZIDREN_DB=str(root / "test.sqlite3"), ZIDREN_HTTPS="0",
                   PORT="0", HOST="127.0.0.1")
        env.pop("ZIDREN_DATABASE_URL", None)
        driver = "sqlite"
        if url := env.pop("ZIDREN_ORM_DEMO_TEST_URL", None):
            driver = urlsplit(url).scheme
            if driver == "postgresql":
                driver = "postgres"
            env["ZIDREN_DATABASE_URL"] = url
        invalid = dict(env, ZIDREN_DATABASE_URL="mysql://user:example-secret@db.invalid/")
        failed = subprocess.run([binary, "db-check"], cwd=root, env=invalid, capture_output=True)
        assert failed.returncode and b"example-secret" not in failed.stdout + failed.stderr
        assert not (root / "test.sqlite3").exists()
        for command in ["migrate", "migrate", "db-check"]:
            subprocess.run([binary, command], cwd=root, env=env, check=True)
        with serve(binary, env) as port:
            path = f"http://127.0.0.1:{port}/api/books"
            with urlopen(path, timeout=15) as result:
                body = json.load(result)
                assert body["driver"] == driver and len(body["books"]) == 2
            with urlopen(path + "?available=true", timeout=15) as result:
                assert json.load(result)["books"] == [
                    {"id": 1, "title": "The Moonstone", "available": True}
                ]
        print(f"ORM example passed on {driver}.")


if __name__ == "__main__":
    main()
