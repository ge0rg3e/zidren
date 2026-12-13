"""Exercise Studio JSON routes and page actions against the same temporary database."""
import json
import os
import shutil
import subprocess
import tempfile
from http.client import HTTPConnection
from pathlib import Path

from studio import Browser, serve


def api(client, method="GET", path="/api/tasks", status=200, data=None, **extra):
    headers = {"Cookie": client.cookie, "X-Zidren-CSRF": client.csrf}
    if data is not None:
        headers["Content-Type"] = "application/json; charset=utf-8"
    headers.update(extra)
    if data is not None and not isinstance(data, bytes):
        data = json.dumps(data).encode()
    conn = HTTPConnection("127.0.0.1", client.port, timeout=15)
    try:
        conn.request(method, path, data, headers)
        response = conn.getresponse()
        body = response.read()
        assert response.status == status, (method, path, status, response.status)
        assert response.getheader("Content-Type") == "application/json"
        assert response.getheader("Cache-Control") == "private, no-store"
        assert response.getheader("X-Content-Type-Options") == "nosniff"
        if status == 405:
            assert set(response.getheader("Allow").split(", ")) == {"GET", "HEAD", "POST"}
        if method in ("HEAD", "GET") and status == 200:
            assert response.getheader("X-Zidren-CSRF") == client.csrf
        if method == "HEAD":
            assert not body
            return
        result = json.loads(body)
        if status >= 400:
            assert set(result) == {"error"} and result["error"]
        return result
    finally:
        conn.close()


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    with tempfile.TemporaryDirectory() as tmp:
        binary = Path(tmp) / name
        shutil.copy2(Path("examples/studio/dist") / name, binary)
        env = dict(os.environ, ZIDREN_DB=str(Path(tmp) / "db.sqlite3"),
                   ZIDREN_HTTPS="0", PORT="0", HOST="127.0.0.1")
        for key in ("ZIDREN_SMTP_HOST", "ZIDREN_SMTP_USER", "ZIDREN_SMTP_PASSWORD", "ZIDREN_MAIL_FROM"):
            env.pop(key, None)
        subprocess.run([binary, "migrate"], cwd=tmp, env=env, check=True)
        with serve(binary, env) as port:
            a, b = Browser(port), Browser(port)
            api(a, status=403)
            for client in (a, b):
                client.request()
                client.request("demo", 303)
            api(a, "HEAD")
            api(a, "DELETE", status=405)
            assert len(api(a)["tasks"]) == 5
            assert len(api(a, path="/api/tasks?status=done")["tasks"]) == 2
            api(a, path="/api/tasks?status=unknown", status=422)
            api(a, path="/api/tasks/missing", status=404)
            api(a, "POST", status=415)
            api(a, "POST", status=400, data=b"{")
            api(a, "POST", status=413, data=b"x" * 65537)
            api(a, "POST", status=422, data={"title": "Missing category"})
            api(a, "POST", status=422, data={"title": " ", "category": "Design"})
            item = {"title": "API draft", "category": "Design"}
            for headers in [{"X-Zidren-CSRF": ""}, {"X-Zidren-CSRF": b.csrf},
                            {"Sec-Fetch-Site": "cross-site"}]:
                api(a, "POST", status=403, data=item, **headers)
            created = api(a, "POST", status=201, data=item)
            path = f"/api/tasks/{created['id']}"
            assert api(a, path=path) == dict(item, id=created["id"], done=False)
            assert "API draft" in a.request() and len(api(a)["tasks"]) == 6
            replacement = dict(item, title="Updated via API", done=False)
            for method, data in [("GET", None), ("PATCH", {"done": True}),
                                 ("PUT", replacement), ("DELETE", None)]:
                api(b, method, path, 404, data)
            assert api(a, path=path) == created
            assert api(a, "PUT", path, data=replacement)["title"] == replacement["title"]
            api(a, "PATCH", path, 422, {"done": "invalid"})
            assert api(a, "PATCH", path, data={"done": True})["done"]
            assert "3 of 6 complete" in a.request()
            a.request("rename", 303, id=created["id"], title="From the page")
            assert api(a, "DELETE", path)["title"] == "From the page"
            api(a, path=path, status=404)
            assert len(api(a)["tasks"]) == 5
            a.request("logout", 303)
            api(a, status=403)
    print("JSON routes, validation, session isolation and Studio form interoperability passed.")


if __name__ == "__main__":
    main()
