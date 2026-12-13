"""Exercise the local inbox and both account flows in a disposable Studio app."""
import hashlib
import os
import re
import secrets
import shutil
import sqlite3
import subprocess
import tempfile
from contextlib import closing
from pathlib import Path

from studio import Browser, serve


def codes(root):
    mail = subprocess.check_output(["zidren", "mail"], cwd=root, text=True)
    return re.findall(r"^Code: ([0-9a-f]{32})$", mail, re.MULTILINE)


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    source = Path("examples/studio/.zidren/dev/target/debug") / name
    with tempfile.TemporaryDirectory() as tmp:
        app = Path(tmp) / "demo"
        subprocess.run(["zidren", "new", "demo", "--template", "studio"], cwd=tmp, check=True)
        binary = app / name
        shutil.copy2(source, binary)
        db = app / "test.sqlite3"
        env = dict(os.environ, ZIDREN_DB=str(db), ZIDREN_HTTPS="0", PORT="0", HOST="127.0.0.1")
        with serve(binary, env) as port, closing(sqlite3.connect(db)) as conn:
            a, b, guest, second = [Browser(port) for _ in range(4)]
            for client in (a, b, guest, second):
                client.request()
            path = "/account"
            email = "test@example.invalid"
            old, new = secrets.token_hex(16), secrets.token_hex(16)
            a.request("register", 303, email=email, password=old)
            second.request("login", 303, email=email, password=old)
            guest.request("demo", 303)
            guest.request("send_verification", 403, path)
            a.request("send_verification", 303, path)
            first, = codes(app)
            assert first not in a.request(path=path)
            a.request("send_verification", 303, path)
            latest, = set(codes(app)) - {first}
            a.request("verify", 422, path, code=first)
            guest.request("verify", 422, path, code=latest)
            b.request("reset", 422, path, code=latest, password=new, confirmation=new)
            assert "Email verified" in a.request("verify", 303, path, code=latest)
            a.request("verify", 422, path, code=latest)
            unknown = b.request("forgot", 303, path, email="missing@example.invalid")
            assert len(codes(app)) == 2
            assert unknown == b.request("forgot", 303, path, email=email.upper())
            assert "If the account exists" in unknown
            assert "If the account exists" not in b.request(path=path)
            expired, = set(codes(app)) - {first, latest}
            conn.execute("UPDATE zidren_codes SET expires=0")
            conn.commit()
            b.request("reset", 422, path, code=expired, password=new, confirmation=new)
            b.request("forgot", 303, path, email=email)
            code, = set(codes(app)) - {first, latest, expired}
            stored, = conn.execute("SELECT code_hash FROM zidren_codes").fetchone()
            assert stored == hashlib.sha256(code.encode()).hexdigest()
            a.request("verify", 422, path, code=code)
            b.request("reset", 422, path, code=code, password=new, confirmation=old)
            b.request("reset", 422, path, code=code, password="short", confirmation="short")
            html = b.request("reset", 303, path, code=code, password=new, confirmation=new)
            assert "Password updated" in html and new not in html and code not in html
            b.request("reset", 422, path, code=code, password=old, confirmation=old)
            for client in (a, second):
                assert "Try the live demo" in client.request()
            assert "Guest workspace" in guest.request()
            b.request("login", 422, email=email, password=old)
            assert "Verified" in b.request("login", 303, email=email, password=new)
            assert not conn.execute("SELECT * FROM zidren_codes").fetchall()
    print("Local mail, verification, reset, code expiry and session revocation passed.")


if __name__ == "__main__":
    main()
