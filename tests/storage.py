"""Run against the storage demo with Playwright, SQLite and an isolated S3 fixture."""
import hashlib
import hmac
import os
import shutil
import sqlite3
import subprocess
import tempfile
import threading
from contextlib import closing
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def register(page, base, user):
    page.set_default_timeout(12000)
    page.goto(base)
    page.locator("section input[type=email]").first.fill(user + "@example.org")
    page.locator("section input[type=password]").first.fill("test storage password")
    page.get_by_text("Create account").click()
    expect(page.locator("h1")).to_have_text("My files")
    page.evaluate("window.originalDocument = true")


def upload(page, name, data, kind="original", mime="text/plain"):
    page.locator("input[type=file]").set_input_files({"name": name, "mimeType": mime, "buffer": data})
    page.locator("select").select_option(kind)
    return submit(page)


def submit(page):
    with page.expect_response(lambda r: r.request.method == "POST", timeout=60000) as result:
        page.get_by_role("button", name="Upload").click()
    expect(page.locator(".uploader")).not_to_have_attribute("aria-busy", "true", timeout=60000)
    assert page.evaluate("window.originalDocument")
    return result.value


def csrf(page):
    return page.locator(".uploader input[name=_csrf]").input_value()


def check(browser, base, db, disk):
    page, other = browser.new_page(), browser.new_page()
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    register(page, base, "owner")
    register(other, base, "second")
    page.evaluate("""() => {
      window.sent = false;
      new MutationObserver(list => {
        if (list.some(m => m.target.value > 0)) window.sent = true;
      }).observe(document.querySelector('progress'), {attributes:true});
    }""")
    data = b"<script>should never render</script>" * 9000
    response = upload(page, "report 1.html", data)
    assert response.status == 200, (response.status, response.text()[:400])
    assert page.evaluate("window.sent")
    link = page.locator("article a")
    expect(link).to_have_text("report 1.html")
    url = base + link.get_attribute("href")
    key = url.rsplit("/", 1)[1]
    assert len(key) == 64 and (disk / key).read_bytes() == data
    res = page.request.get(url)
    assert res.body() == data and res.headers["content-type"] == "application/octet-stream"
    assert res.headers["content-disposition"].startswith("attachment; filename*=UTF-8''report%201.html")
    assert res.headers["x-content-type-options"] == "nosniff"
    assert "no-store" in res.headers["cache-control"]
    head = page.request.head(url)
    assert head.status == 200 and int(head.headers["content-length"]) == len(data)
    assert other.request.get(url).status == 404
    assert other.request.head(url).status == 404
    assert other.request.post(url).status == 405
    (disk / key).write_bytes(b"x" * len(data))
    assert page.request.get(url).status >= 400
    (disk / key).write_bytes(data)
    guest = browser.new_context()
    assert guest.request.get(url).status == 404
    for op in ("share", "delete", "revoke"):
        assert other.request.post(base, form={"_action": op, "_csrf": csrf(other), "id": key}).status == 404

    token = csrf(page)
    fields = {"_csrf": token, "_action": "upload", "format": "original"}
    parts = dict(fields, file={"name": "a.txt", "mimeType": "text/plain", "buffer": b"data"})
    assert page.request.post(base, form=fields).status == 415
    assert page.request.post(base, multipart=dict(parts, _csrf="bad")).status == 403
    assert page.request.post(base, multipart=dict(parts, _action="delete")).status == 403
    assert page.request.post(base, multipart=parts, headers={"Origin": "https://example.invalid"}).status == 403
    assert page.request.post(base, form=dict(fields, text="x" * 66000)).status == 413
    for length in (8 * 1024 * 1024 + 1, 9000000):
        huge = dict(parts, file=dict(parts["file"], buffer=b"x" * length))
        assert page.request.post(base, multipart=huge).status == 413

    def share():
        with page.expect_response(lambda r: r.request.method == "POST"):
            page.locator("article form[data-zidren-action=share] button").click()
        expect(page.locator("article [aria-busy]")).to_have_count(0)
        return base + page.locator("aside a").get_attribute("href")

    first = share()
    assert guest.request.get(first).body() == data
    assert guest.request.get(first + "&token=other").status == 404
    second = share()
    assert guest.request.get(first).status == 404
    assert guest.request.get(second).body() == data
    page.get_by_text("Revoke", exact=True).click()
    expect(page.locator("aside")).to_have_count(0)
    assert guest.request.get(second).status == 404
    third = share()
    with closing(sqlite3.connect(db)) as conn:
        conn.execute("UPDATE zidren_files SET share_until=unixepoch()-1")
        conn.commit()
    assert guest.request.get(third).status == 404
    fourth = share()
    page.get_by_text("Delete", exact=True).click()
    expect(page.locator("article")).to_have_count(0)
    assert guest.request.get(fourth).status == 404 and not (disk / key).exists()
    assert upload(page, "fake.png", b"<svg/>", "webp", "image/png").status == 422
    expect(page.locator("[role=alert]")).to_contain_text("PNG")
    for kind, width in [("webp", 1500), ("avif", 100)]:
        page.evaluate("""async width => {
          const canvas = document.createElement('canvas');
          canvas.width = width; canvas.height = width / 2;
          canvas.getContext('2d').fillRect(0,0,width,width/2);
          const dt = new DataTransfer();
          dt.items.add(new File([await new Promise(r=>canvas.toBlob(r))], 'photo.png', {type:'image/png'}));
          document.querySelector('[data-dropzone]').dispatchEvent(new DragEvent('drop', {dataTransfer:dt,bubbles:true}));
        }""", width)
        expect(page.locator("[data-preview]")).to_be_visible()
        expect(page.locator("[data-filename]")).to_have_text("photo.png")
        page.locator("select").select_option(kind)
        result = submit(page)
        assert result.status == 200, result.status
        image = page.locator('article img[alt="photo.' + kind + '"]')
        expect(image).to_be_visible()
        image.evaluate("el => el.decode()")
        assert image.evaluate("el => el.naturalWidth") == min(width, 1200)
        assert image.evaluate("el => el.naturalHeight") == min(width, 1200) // 2
        expect(page.locator("[data-preview]")).to_be_hidden()
        page.set_viewport_size({"width": 360, "height": 780})
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    # Change the selection during the request. The patch must keep the new file.
    page.evaluate("""() => {
      const input = document.querySelector('input[type=file]');
      const select = name => {
        const dt = new DataTransfer();
        dt.items.add(new File(['hello'], name));
        input.files = dt.files;
        input.dispatchEvent(new Event('input',{bubbles:true}));
        input.dispatchEvent(new Event('change',{bubbles:true}));
      };
      select('first.txt');
      input.form.requestSubmit();
      select('next.txt');
    }""")
    expect(page.get_by_text("first.txt", exact=True)).to_be_visible()
    expect(page.locator("[data-filename]")).to_have_text("next.txt")
    assert page.evaluate("window.originalDocument")
    before = set(disk.iterdir())
    with closing(sqlite3.connect(db)) as conn:
        conn.execute("UPDATE zidren_files SET size_bytes=104857600 WHERE file_name='first.txt'")
        conn.commit()
    assert upload(page, "overflow.txt", b"quota").status == 422
    expect(page.locator("[role=alert]")).to_contain_text("Storage limit")
    assert set(disk.iterdir()) == before
    # Native forms work even when scripting is disabled.
    native = browser.new_page(java_script_enabled=False)
    native.goto(base)
    native.locator("section input[type=email]").first.fill("native@example.org")
    native.locator("section input[type=password]").first.fill("test storage password")
    native.get_by_text("Create account").click()
    native.locator("input[type=file]").set_input_files({"name":"native.txt","mimeType":"text/plain","buffer":b"native"})
    native.get_by_role("button", name="Upload").click()
    expect(native.locator("article a")).to_have_text("native.txt")
    native.close()
    assert not errors, errors
    guest.close()
    page.close()
    other.close()


class Bucket(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def handle_object(self):
        url = urlsplit(self.path)
        params = parse_qs(url.query)
        assert url.path.startswith("/test-bucket/zidren/")
        assert "test-secret" not in self.path
        assert params["X-Amz-Expires"] == ["60"]
        # Recompute the SigV4 signature independently of the Rust client.
        scope = params["X-Amz-Credential"][0].split("/")
        assert scope[0] == "test-key" and scope[2] == self.server.region
        secret = b"AWS4test-secret"
        for item in scope[1:]:
            secret = hmac.digest(secret, item.encode(), "sha256")
        query = "&".join(sorted(x for x in url.query.split("&") if not x.startswith("X-Amz-Signature=")))
        request = "\n".join([self.command, url.path, query, "host:" + self.headers["host"] + "\n", "host", "UNSIGNED-PAYLOAD"])
        message = "\n".join(["AWS4-HMAC-SHA256", params["X-Amz-Date"][0], "/".join(scope[1:]),
                             hashlib.sha256(request.encode()).hexdigest()])
        assert hmac.new(secret, message.encode(), hashlib.sha256).hexdigest() == params["X-Amz-Signature"][0]
        body = b""
        if self.command == "PUT":
            data = self.rfile.read(int(self.headers["Content-Length"]))
            if data == b"redirect":
                self.send_response(307)
                self.send_header("Location", "/forbidden")
                self.end_headers()
                return
            self.server.files[url.path] = data
        elif self.command == "DELETE":
            del self.server.files[url.path]
        else:
            body = self.server.files[url.path]
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    do_GET = do_PUT = do_DELETE = handle_object


def main():
    for key in list(os.environ):
        if key.startswith("ZIDREN_"):
            del os.environ[key]
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        db, disk = root / "test.sqlite3", root / "private"
        os.environ.update(ZIDREN_DB=str(db), ZIDREN_STORAGE_DIR=str(disk))
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/storage", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"), dirs_exist_ok=True)
        subprocess.run(["zidren", "db", "migrate"], cwd=root, check=True)
        binary = root / ".zidren/dev/target/debug" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
        with sync_playwright() as pw, ThreadingHTTPServer(("127.0.0.1", 0), Bucket) as remote:
            browser = pw.chromium.launch()
            with serve([binary], root) as port:
                check(browser, f"http://127.0.0.1:{port}", db, disk)
            print("Local files, permissions, temporary links, previews, progress and image processing passed.")
            remote.files = {}
            threading.Thread(target=remote.serve_forever, daemon=True).start()
            os.environ.update(ZIDREN_STORAGE_ENDPOINT=f"http://127.0.0.1:{remote.server_port}",
                              ZIDREN_STORAGE_BUCKET="test-bucket", ZIDREN_STORAGE_ACCESS_KEY_ID="test-key",
                              ZIDREN_STORAGE_SECRET_ACCESS_KEY="test-secret")
            for driver in ("s3", "r2", "minio"):
                os.environ["ZIDREN_STORAGE_DRIVER"] = driver
                remote.region = "auto" if driver == "r2" else "us-east-1"
                with serve([binary], root) as port:
                    base = f"http://127.0.0.1:{port}"
                    page = browser.new_page()
                    register(page, base, driver)
                    response = upload(page, "sample.txt", b"private")
                    assert response.status == 200, (driver, response.status, response.text()[:400])
                    assert "test-secret" not in response.text() and "X-Amz-" not in response.text()
                    url = base + page.locator("article a").get_attribute("href")
                    assert page.request.get(url).body() == b"private"
                    page.get_by_text("Delete", exact=True).click()
                    expect(page.locator("article")).to_have_count(0)
                    assert not remote.files
                    assert upload(page, "sample.txt", b"redirect").status >= 400
                    page.close()
                    print(driver, "signed PUT, GET and DELETE passed.")
            remote.shutdown()
            browser.close()


if __name__ == "__main__":
    main()
