"""Exercise a compiled Studio app using a new local database and a private port."""
import os
import re
import secrets
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from contextlib import contextmanager, closing
from http.client import HTTPConnection
from pathlib import Path
from urllib.parse import urlencode


@contextmanager
def serve(binary, env):
    proc = subprocess.Popen(
        [binary], cwd=binary.parent, env=env, stdout=subprocess.PIPE,
        text=True, encoding="utf-8"
    )
    try:
        for line in proc.stdout:
            if "listening on" in line:
                yield int(line.strip().rsplit(":", 1)[1])
                break
        else:
            raise RuntimeError("Server exited during startup")
    finally:
        proc.terminate()
        proc.wait(timeout=10)


class Browser:
    def __init__(self, port):
        self.port = port
        self.cookie = ""
        self.csrf = ""

    def request(self, action=None, status=200, path="/", location=None, **values):
        conn = HTTPConnection("127.0.0.1", self.port, timeout=30)
        headers = {"Cookie": self.cookie}
        if action:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
            body = urlencode({"_action": action, "_csrf": self.csrf, **values})
            conn.request("POST", path, body, headers)
        else:
            conn.request("GET", path, headers=headers)
        response = conn.getresponse()
        html = response.read().decode()
        conn.close()
        assert response.status == status, (action, status, response.status)
        if cookie := response.getheader("Set-Cookie"):
            assert "HttpOnly" in cookie and "SameSite=Lax" in cookie
            self.cookie = cookie.split(";", 1)[0]
        if token := re.search('name="_csrf" value="([^"]+)"', html):
            self.csrf = token[1]
        if status == 303:
            destination = response.getheader("Location")
            assert destination == (location or path)
            return self.request(path=destination)
        return html


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    source = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("examples/studio/dist") / name
    with tempfile.TemporaryDirectory() as tmp:
        binary = Path(tmp) / name
        shutil.copy2(source, binary)
        db = Path(tmp) / "db.sqlite3"
        env = dict(os.environ, ZIDREN_DB=str(db), ZIDREN_HTTPS="0", PORT="0", HOST="127.0.0.1")
        for key in ("ZIDREN_SMTP_HOST", "ZIDREN_SMTP_USER", "ZIDREN_SMTP_PASSWORD", "ZIDREN_MAIL_FROM"):
            env.pop(key, None)
        for _ in range(2):
            subprocess.run([binary, "migrate"], cwd=tmp, env=env, check=True)
        email = "test@example.invalid"
        password = secrets.token_urlsafe(24)
        with serve(binary, env) as port:
            a = Browser(port)
            b = Browser(port)
            a.request()
            b.request()
            assert "Email delivery is disabled" in a.request(path="/account")
            a.request("forgot", 422, path="/account", email=email)
            assert not (Path(tmp) / ".zidren/mail").exists()
            a.request("demo", 403, _csrf=b.csrf)
            a.request("register", 422, email=email, password="short")
            before = a.cookie
            a.request("register", 303, email=email, password=password)
            assert before != a.cookie
            a.request("add", 422, category="Product", title="   ")
            html = a.request("add", 303, path="/?q=notes+%26+tasks", category="Design", title="Write <b>guide</b>")
            assert "Write &lt;b&gt;guide&lt;/b&gt;" in html
            assert password not in html
            with closing(sqlite3.connect(db)) as conn:
                encoded = conn.execute("select password_hash from zidren_users").fetchone()[0]
                assert encoded.startswith("$argon2id$") and password not in encoded
                task = conn.execute("select id from tasks").fetchone()[0]
            other = b.request("demo", 303)
            assert "Write &lt;b&gt;" not in other and "2 of 5 complete" in other
            b.request("toggle", 403, id=task)
            b.request("rename", 403, id=task, title="Wrong owner")
            b.request("delete", 403, id=task)
            signed_out = b.request("logout", 303, path="/account?from=tasks", location="/")
            assert "You signed out." in signed_out and "Try the live demo" in signed_out
            assert "You signed out." not in b.request()
            assert "Write &lt;b&gt;" in a.request("rename", 422, id=task, title="  ")
            a.request("rename", 303, id=task, title="  Updated <title>  ")
            assert "1 of 1 complete" in a.request("toggle", 303, id=task)
            saved_cookie = a.cookie
        with serve(binary, env) as port:
            a.port = port
            html = a.request()
            assert "1 of 1 complete" in html and ">Updated &lt;title&gt;<" in html
            a.request("logout", 303)
            b = Browser(port)
            b.cookie = saved_cookie
            assert "Try the live demo" in b.request()
            a.request("login", 422, email=email, password=secrets.token_urlsafe(16))
            assert "1 of 1 complete" in a.request("login", 303, email=email, password=password)
            a.request("delete", 303, id=task)
            with closing(sqlite3.connect(db)) as conn:
                assert conn.execute("select count(*) from tasks").fetchone()[0] == 0
                assert conn.execute("select count(*) from zidren_users").fetchone()[0] == 1
        print("Studio migrations, form validation, session isolation and persistence passed.")


if __name__ == "__main__":
    main()
