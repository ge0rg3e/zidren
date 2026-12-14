"""Exercise local previews and a disposable loopback SMTP relay. Requires Playwright and OpenSSL."""
import json
import os
import shutil
import socket
import sqlite3
import ssl
import subprocess
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from email import policy
from email.parser import BytesParser
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def reset():
    for key in list(os.environ):
        if key.startswith("ZIDREN_"):
            del os.environ[key]


def preview(root, binary, browser):
    reset()
    os.environ["ZIDREN_DATABASE_URL"] = "unused"
    os.environ["ZIDREN_SMTP_PASSWORD"] = "ignored-in-dev"
    with serve([binary], root) as port:
        page = browser.new_page(viewport={"width": 375, "height": 860})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(f"http://127.0.0.1:{port}/")
        template = f"http://127.0.0.1:{port}/_zidren/mail/"
        sample = root / "app/emails/receipt.json"
        original = sample.read_bytes()
        try:
            receipt = page.request.get(template + "receipt")
            assert receipt.status == 200 and "sandbox" in receipt.headers["content-security-policy"]
            assert "Order #1042" in receipt.text() and "Field notes" in receipt.text()
            assert "Payment received." in receipt.text() and "<script" not in receipt.text()
            data = json.loads(original)
            data["customer"]["name"] = "<Root>"
            data["items"] = []
            del data["paid"]
            sample.write_text(json.dumps(data))
            receipt = page.request.get(template + "receipt").text()
            assert "No items yet." in receipt and "View your order" in receipt
            assert "&lt;Root&gt;" in receipt and "<Root>" not in receipt
            for invalid in [dict(data, extra=True), {}, dict(data, order={"number": "a\nBcc: other", "total": "1", "url": "/"})]:
                sample.write_text(json.dumps(invalid))
                assert page.request.get(template + "receipt").status == 422
            assert page.request.get(template + "unknown").status == 422
            assert page.request.get(template + "welcome").status == 200
        finally:
            sample.write_bytes(original)
        page.evaluate("window.originalDocument = true")
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        for mode, name, message in [("direct", "A <B> & C", "Saved"), ("job", "Sam", "queued")]:
            page.get_by_label("First name").fill(name)
            expect(page.locator("h2")).to_have_text(f"Hello, {name}!")
            page.locator("select").select_option(mode)
            page.get_by_role("button", name="Send preview").click()
            expect(page.get_by_role("status")).to_contain_text(message)
            for _ in range(50):
                messages = list((root / ".zidren/mail").glob("*.txt"))
                if any(f"Hello, {name}!" in p.read_text() for p in messages):
                    break
                time.sleep(.1)
            else:
                raise AssertionError("Missing mail preview")
        inbox = subprocess.check_output(["zidren", "mail"], cwd=root, text=True)
        assert inbox.count("Subject: Welcome to Zidren") == 2
        assert "A &lt;B&gt; &amp; C" in inbox and "Hello, Sam!" in inbox
        assert "Code:" not in inbox and "ignored-in-dev" not in inbox
        assert not (root / ".zidren/app.sqlite3").exists()
        assert page.evaluate("window.originalDocument") and not errors
        page.close()
        print("Local mail, HTML escaping, CLI inbox and embedded worker OK")


def fixture(root):
    (root / "app/routes").mkdir(parents=True, exist_ok=True)
    (root / "zidren.toml").write_text('name = "SMTP test"\nstate = "database"\n')
    subprocess.run(["zidren", "make", "mail"], cwd=root, check=True)
    (root / "app/routes/page.zidren").write_text(
        '<form action={actions.send}><button>Send</button></form>')
    (root / "app/routes/server.rs").write_text("""
use zidren_actions::{HttpContext, Form, Data, Result, json};
pub fn load(_: &HttpContext) -> Result<Data> { Ok(json!({})) }
pub fn action(ctx: &mut HttpContext, _: &str, form: &Form) -> Result<()> {
    if form.get("queue")?.is_some() {
        ctx.jobs().dispatch("mail", Data::Null)?;
        return Ok(());
    }
    ctx.mail().to("test@example.org").subject("Report")
        .reply_to("team@example.org").text("Ready").send()
}
""")
    (root / "app/jobs.rs").write_text("""
use zidren_actions::{HttpContext, Job, Data, Result};
pub fn handle(ctx: &HttpContext, _: &Job) -> Result<Data> {
    #[derive(serde::Serialize)]
    struct Props { name: &'static str }
    ctx.mail().to("test@example.org").send_template("welcome", Props { name:"A & B" })?;
    Ok(Data::Null)
}
""")


def certificate(root):
    def openssl(*args):
        subprocess.run(["openssl", *args], cwd=root, check=True, capture_output=True)
    openssl("req", "-x509", "-nodes", "-newkey", "rsa:2048", "-keyout", "ca.key",
            "-out", "ca.pem", "-days", "1", "-subj", "/CN=Zidren test CA",
            "-addext", "basicConstraints=critical,CA:TRUE")
    openssl("req", "-nodes", "-newkey", "rsa:2048", "-keyout", "smtp.key",
            "-out", "smtp.csr", "-subj", "/CN=localhost")
    (root / "ext").write_text("subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth\n")
    openssl("x509", "-req", "-in", "smtp.csr", "-CA", "ca.pem", "-CAkey", "ca.key",
            "-CAcreateserial", "-out", "smtp.pem", "-days", "1", "-extfile", "ext")
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.load_cert_chain(root / "smtp.pem", root / "smtp.key")
    return tls


def receive(server, tls, mode, reject=False):
    conn, _ = server.accept()
    conn.settimeout(12)
    with conn:
        if mode == "starttls":
            conn.sendall(b"220 localhost\r\n")
            with conn.makefile("rb") as stream:
                assert stream.readline().startswith(b"EHLO ")
                conn.sendall(b"250-localhost\r\n250 STARTTLS\r\n")
                assert stream.readline() == b"STARTTLS\r\n"
                conn.sendall(b"220 Go ahead\r\n")
        with tls.wrap_socket(conn, server_side=True) as secure, secure.makefile("rb") as stream:
            if mode == "implicit":
                secure.sendall(b"220 localhost\r\n")
            assert stream.readline().startswith(b"EHLO ")
            secure.sendall(b"250-localhost\r\n250 AUTH PLAIN\r\n")
            assert stream.readline().startswith(b"AUTH PLAIN ")
            secure.sendall(b"235 OK\r\n")
            assert stream.readline().startswith(b"MAIL FROM:<sender@example.org>")
            secure.sendall(b"250 OK\r\n")
            assert stream.readline().startswith(b"RCPT TO:<test@example.org>")
            secure.sendall(b"250 OK\r\n")
            assert stream.readline() == b"DATA\r\n"
            secure.sendall(b"354 Go ahead\r\n")
            data = bytearray()
            while True:
                line = stream.readline()
                assert line
                if line == b".\r\n":
                    break
                data.extend(line)
            secure.sendall(b"451 Try later\r\n" if reject else b"250 Accepted\r\n")
            if stream.readline().startswith(b"QUIT"):
                secure.sendall(b"221 Bye\r\n")
            return BytesParser(policy=policy.default).parsebytes(data)


def smtp(root, app, browser):
    reset()
    tls = certificate(root)
    db = root / "mail.sqlite3"
    os.environ["ZIDREN_DB"] = str(db)
    subprocess.run([app, "migrate"], cwd=root, check=True)
    with socket.socket() as server, ThreadPoolExecutor(max_workers=1) as pool:
        server.bind(("127.0.0.1", 0))
        server.listen()
        server.settimeout(12)
        os.environ.update(ZIDREN_SMTP_HOST="127.0.0.1", ZIDREN_SMTP_USER="test",
                          ZIDREN_SMTP_PASSWORD="local-test-only", ZIDREN_MAIL_FROM="sender@example.org",
                          ZIDREN_SMTP_CA=str(root / "ca.pem"), ZIDREN_SMTP_PORT=str(server.getsockname()[1]))
        for key, value in [("ZIDREN_SMTP_TLS", "disabled"), ("ZIDREN_SMTP_PORT", "0"),
                           ("ZIDREN_SMTP_PASSWORD", ""), ("ZIDREN_MAIL_FROM", "invalid")]:
            p = subprocess.run([app], cwd=root, env={**os.environ, key: value, "PORT": "0"},
                               capture_output=True, timeout=10)
            assert p.returncode and key.encode() in p.stderr and b"local-test-only" not in p.stderr
        for mode in ("implicit", "starttls"):
            os.environ["ZIDREN_SMTP_TLS"] = mode
            with serve([app], root) as port:
                url = f"http://127.0.0.1:{port}/"
                page = browser.new_page()
                page.goto(url)
                assert page.request.get(url + "_zidren/mail/welcome").status == 404
                token = page.locator("input[name=_csrf]").input_value()
                form = {"_action": "send", "_csrf": token}
                pending = pool.submit(receive, server, tls, mode)
                response = page.request.post(url, form=form)
                msg = pending.result()
                assert response.ok and msg["Subject"] == "Report"
                assert msg["Reply-To"] == "team@example.org" and msg.get_content().strip() == "Ready"
                assert page.request.post(url, form={**form, "queue": "1"}).ok
                page.close()
            with closing(sqlite3.connect(db)) as sql:
                for reject in (True, False):
                    pending = pool.submit(receive, server, tls, mode, reject)
                    subprocess.run([app, "worker", "--once"], cwd=root, check=True, timeout=25)
                    msg = pending.result()
                    assert msg["Subject"] == "Welcome to Zidren"
                    assert "A & B!" in msg.get_body(("plain",)).get_content()
                    assert "A &amp; B!" in msg.get_body(("html",)).get_content()
                    if reject:
                        assert sql.execute("SELECT COUNT(*) FROM zidren_jobs WHERE status='queued' AND attempts=1").fetchone()[0] == 1
                        sql.execute("UPDATE zidren_jobs SET run_at=0 WHERE status='queued'")
                        sql.commit()
                    else:
                        assert sql.execute("SELECT COUNT(*) FROM zidren_jobs WHERE status<>'completed' OR attempts<>2").fetchone()[0] == 0
            print(mode, "direct delivery, worker rejection and retry OK")


def main():
    reset()
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        root = Path(tmp) / "preview"
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/mail", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"))
        subprocess.run(["zidren", "check"], cwd=root, check=True)
        subprocess.run(["cargo", "build", "--bin", "zidren-app", "--target-dir", "target"],
                       cwd=root / ".zidren/dev", check=True)
        preview(root, root / ".zidren/dev/target/debug" / name, browser)
        reset()
        root = Path(tmp) / "production"
        fixture(root)
        subprocess.run(["zidren", "build"], cwd=root, check=True)
        smtp(root, root / "dist" / name, browser)
        browser.close()


if __name__ == "__main__":
    main()
