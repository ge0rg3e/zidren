"""Exercise the browser client against a separate CORS origin and a local API."""
import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


PAGE = """<script>
  let api = http("ORIGIN/v1/")
  let local = http()
  let first = http("api").get()
  let current = http("api/item")
  let mut id = 42
  let mut title = "Draft"
  let term = "a & b=#?/"
  fn load() { api.get("/items/{id}?q={term}") }
  fn save() {
    api.patch("/items/{id}", {
      title, published: true
    }, { headers: { "X-Client": "Zidren" }, timeout: 5000 })
  }
</script>
<input aria-label="Title" bind:value={title} />
<button onclick={load}>Read</button>
<button onclick={() => api.post("/items", { title, tags: [1,2] })}>Create</button>
<button onclick={() => api.put("/items/{id}", { name: title.trim() })}>Replace</button>
<button onclick={save}>Update</button>
<button onclick={() => api.delete("/items/{id}")}>Delete</button>
<button onclick={() => api.get("/slow", {timeout: 50})}>Timeout</button>
<button onclick={() => api.get("/missing")}>Missing</button>
<button onclick={() => api.get("/redirect")}>Redirect</button>
<button onclick={() => local.patch("/api/item", { title })}>Local</button>
<button onclick={() => current.patch({ title })}>Bound</button>
<button onclick={() => http("api/item").post({ title })}>Direct</button>
<button onclick={() => http("ORIGIN/v1/direct/{id}").get({ params: { title } })}>External</button>
<b>{first.data.name}</b>
<em>{current.status}</em>
<button onclick={() => local.get("ORIGIN/v1/items", { params: { q: term, tag: [1,2] } })}>Absolute</button>
<output>{local.status}</output>
{#await api}
  <p>Loading</p>
{:then result}
  <p role="status">{api.status} {result.method}</p>
{:catch problem}
  <p role="alert">{problem.status} {problem.message}</p>
{/await}
"""


class API(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_OPTIONS(self):
        self.send_response(204)
        self.send_header("Access-Control-Allow-Origin", "*")
        self.send_header("Access-Control-Allow-Methods", "GET, POST, PUT, PATCH, DELETE")
        self.send_header("Access-Control-Allow-Headers", "Content-Type, X-Client")
        self.end_headers()

    def do_GET(self):
        data = self.rfile.read(int(self.headers.get("content-length", 0)))
        self.server.calls.append((self.command, self.path, self.headers, json.loads(data) if data else None))
        if self.path.endswith("/slow"):
            time.sleep(.4)
        status = {"/v1/missing": 422, "/v1/redirect": 302}.get(
            self.path, {"POST": 201, "DELETE": 204}.get(self.command, 200))
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.send_header("Access-Control-Allow-Origin", "*")
        if status == 302:
            self.send_header("Location", "/unexpected")
        self.end_headers()
        if status != 204 and not self.path.endswith("/slow"):
            self.wfile.write(json.dumps({"method": self.command, "message": "Bad field"}).encode())

    do_POST = do_PUT = do_PATCH = do_DELETE = do_GET


def check(browser, base, remote):
    page = browser.new_page()
    errors, local, tokens = [], [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.context.add_cookies([{"name": "session", "value": "local-only", "url": base}])

    def csrf(route):
        tokens.append(route.request.url)
        route.fulfill(json={"csrf": "test-token"})

    def patch(route):
        local.append(route.request)
        route.fulfill(status=202, json={"ok": True})

    page.route(base + "/_zidren/csrf", csrf)
    page.route(base + "/api", lambda route: route.fulfill(json={"name": "Loaded on mount"}))
    page.route(base + "/api/item", patch)
    page.goto(base)
    page.evaluate("window.original = document")
    expect(page.locator("b")).to_have_text("Loaded on mount")
    assert not remote.calls
    page.get_by_label("Title").fill(" Changed ")

    def click(name):
        page.get_by_role("button", name=name, exact=True).click()

    for action, expected in [("Read", "200 GET"), ("Create", "201 POST"),
                             ("Replace", "200 PUT"), ("Update", "200 PATCH"), ("Delete", "204")]:
        click(action)
        expect(page.locator("p[role=status]")).to_have_text(expected)
    assert remote.calls[0][1] == "/v1/items/42?q=a%20%26%20b%3D%23%3F%2F"
    assert remote.calls[1][3] == {"title": " Changed ", "tags": [1, 2]}
    assert remote.calls[2][3] == {"name": "Changed"}
    assert remote.calls[3][3] == {"title": " Changed ", "published": True}
    assert remote.calls[3][2]["X-Client"] == "Zidren"
    assert remote.calls[4][3] is None
    for action, expected in [("Missing", "422 Bad field"), ("Redirect", "0 Request failed"),
                             ("Timeout", "0 Request timed out")]:
        click(action)
        expect(page.get_by_role("alert")).to_have_text(expected)
    click("Absolute")
    expect(page.locator("output")).to_have_text("200")
    assert remote.calls[-1][1] == "/v1/items?q=a+%26+b%3D%23%3F%2F&tag=1&tag=2"
    assert not tokens
    click("Local")
    expect(page.locator("output")).to_have_text("202")
    assert len(tokens) == len(local) == 1
    assert local[0].method == "PATCH" and local[0].headers["x-zidren-csrf"] == "test-token"
    assert local[0].post_data_json == {"title": " Changed "}
    click("Bound")
    expect(page.locator("em")).to_have_text("202")
    with page.expect_response(base + "/api/item"):
        click("Direct")
    assert [r.method for r in local] == ["PATCH", "PATCH", "POST"]
    assert all(r.headers["x-zidren-csrf"] == "test-token" for r in local)
    with page.expect_response("**/v1/direct/42?*"):
        click("External")
    assert remote.calls[-1][1] == "/v1/direct/42?title=+Changed+"
    for _, path, headers, _ in remote.calls:
        assert path != "/unexpected" and "Cookie" not in headers and "Referer" not in headers
        assert "X-Zidren-CSRF" not in headers
    assert page.evaluate("window.original === document") and not errors, errors
    page.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, ThreadingHTTPServer(("127.0.0.1", 0), API) as remote:
        threading.Thread(target=remote.serve_forever, daemon=True).start()
        root = Path(tmp)
        routes = root / "app/routes"
        routes.mkdir(parents=True)
        (routes / "page.zidren").write_text(PAGE.replace("ORIGIN", f"http://127.0.0.1:{remote.server_port}"))
        with sync_playwright() as pw:
            browser = pw.chromium.launch()
            for mode in ["hybrid", "client"]:
                remote.calls = []
                (root / "zidren.toml").write_text(f'name="HTTP"\nrender="{mode}"')
                command = ["zidren", "dev", "--port", "0"]
                if mode == "client" and "--release" in sys.argv:
                    subprocess.run(["zidren", "build"], cwd=root, check=True)
                    command = [root / "dist" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")]
                with serve(command, root) as port:
                    check(browser, f"http://127.0.0.1:{port}", remote)
            browser.close()
        remote.shutdown()
    print("Local CSRF, external CORS, all five methods, timeout and redirects passed.")
