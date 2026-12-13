"""Accounts demo, isolated development or release server and disposable authenticator."""
import base64
import hashlib
import hmac
import io
import os
import re
import secrets
import sqlite3
import subprocess
import sys
import time
from contextlib import closing
from urllib.parse import parse_qs, urlsplit

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes as mail_codes
from studio import Browser


def otp(secret, step):
    mac = hmac.new(base64.b32decode(secret), step.to_bytes(8, "big"), hashlib.sha1).digest()
    i = mac[-1] & 15
    value = int.from_bytes(mac[i:i + 4], "big") & 0x7fffffff
    return f"{value % 1000000:06d}"


def check(app, port, browser):
    root = f"http://127.0.0.1:{port}"
    email = "test+factor@example.invalid"
    password = secrets.token_hex(16)
    credentials = dict(email=email, password=password)
    path = "/two-factor"
    owner, peer, visitor = [Browser(port) for _ in range(3)]
    for client in (owner, peer, visitor):
        client.request()
    owner.request("auth.sign_up_email", 303, "/register", **credentials)
    visitor.request("auth.begin_two_factor", 403, path, current_password=password)
    owner.request("auth.begin_two_factor", 422, path, current_password="wrong")
    owner.request("auth.begin_two_factor", 403, path, current_password=password, _csrf=visitor.csrf)
    owner.request("auth.begin_two_factor", 303, path, current_password=password)
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        db.execute("UPDATE zidren_totp_setup SET expires=0")
        db.commit()
    owner.request("auth.confirm_two_factor", 422, path, code="123456")

    page = browser.new_page(viewport={"width": 375, "height": 780})
    page.set_default_timeout(10000)
    page.goto(root)
    page.evaluate("window.original = document")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(password)
    page.get_by_role("button", name="Sign in").click()
    page.get_by_role("link", name="Two-factor authentication").click()
    page.get_by_label("Current password").fill(password)
    page.get_by_text("Set up authenticator").click()
    expect(page.locator(".secret")).to_be_visible()
    secret = page.locator(".secret").inner_text()
    assert len(base64.b32decode(secret)) == 20
    assert secret not in owner.request(path=path)
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    image = page.get_by_role("img", name="Authenticator setup QR code")
    expect(image).to_be_visible()
    if "--decode-qr" in sys.argv:
        import zxingcpp
        from PIL import Image
        qr = zxingcpp.read_barcode(Image.open(io.BytesIO(image.screenshot())))
        assert qr is not None
        uri = urlsplit(qr.text)
        assert uri.scheme == "otpauth" and uri.netloc == "totp"
        assert parse_qs(uri.query)["secret"] == [secret]
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        encrypted, = db.execute("SELECT secret FROM zidren_totp_setup WHERE expires>unixepoch()").fetchone()
        assert base64.b32decode(secret) not in encrypted
    page.get_by_label("Authenticator code").fill("bad")
    page.get_by_text("Turn on 2FA").click()
    expect(page.get_by_role("alert")).to_be_visible()
    step = int(time.time()) // 30
    code = otp(secret, step)
    page.get_by_label("Authenticator code").fill(code)
    page.get_by_text("Turn on 2FA").click()
    rows = page.locator(".recovery code")
    expect(rows).to_have_count(8)
    codes = rows.all_text_contents()
    assert len(set(codes)) == 8 and secret not in page.content()
    assert page.evaluate("window.original === document")
    assert email not in owner.request()
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        encrypted, = db.execute("SELECT secret FROM zidren_totp").fetchone()
        assert base64.b32decode(secret) not in encrypted
        hashes = db.execute("SELECT code_hash FROM zidren_backup_codes").fetchall()
        assert len(hashes) == 8 and all(len(row[0]) == 64 for row in hashes)
        assert not db.execute("SELECT * FROM zidren_totp_setup").fetchall()
    page.reload()
    expect(rows).to_have_count(0)
    assert not any(c in page.content() for c in codes)
    if "--release" in sys.argv:
        # A second instance must fail closed instead of silently abandoning the enrollment.
        binary = app / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
        for key in (None, secrets.token_hex(32)):
            env = {k: v for k, v in os.environ.items() if not k.startswith("ZIDREN_")}
            env.update(PORT="0", HOST="127.0.0.1", ZIDREN_DB=str(app / "test.sqlite3"))
            if key:
                env["ZIDREN_2FA_KEY"] = key
            result = subprocess.run([binary], cwd=app, env=env, capture_output=True, timeout=10)
            assert result.returncode != 0 and b"ZIDREN_2FA_KEY" in result.stderr
    peer.request("auth.sign_in_email", 422, **credentials)
    peer.request("auth.sign_in_email", 422, code=code, **credentials)
    assert email not in peer.request()
    fresh = otp(secret, max(step + 1, int(time.time()) // 30))
    peer.request("auth.sign_in_email", 303, code=fresh, **credentials)
    visitor.request("auth.sign_in_email", 422, code=fresh, **credentials)
    api = browser.new_context().request
    session = api.get(root + "/_zidren/auth/session")
    assert session.json() is None
    headers = {"X-Zidren-CSRF": session.headers["x-zidren-csrf"]}
    login = root + "/_zidren/auth/sign-in/email"
    assert api.post(login, headers=headers, data=credentials).status == 422
    result = api.post(login, headers=headers, data=dict(credentials, code=codes[0]))
    assert result.status == 200 and result.json()["two_factor_enabled"]
    visitor.request("auth.sign_in_email", 422, code=codes[0], **credentials)
    visitor.request("auth.sign_in_email", 303, code=codes[1], **credentials)
    peer.request("auth.regenerate_recovery_codes", 422, path, current_password="wrong", code=codes[2])
    html = peer.request("auth.regenerate_recovery_codes", 200, path, current_password=password, code=codes[2])
    replacement = re.findall(r"[A-Z2-7]{4}(?:-[A-Z2-7]{4}){3}", html)
    assert len(replacement) == 8 and not set(replacement).intersection(codes)
    assert api.get(root + "/_zidren/auth/session").json() is None
    assert email not in visitor.request()
    visitor.request("auth.sign_in_email", 422, code=codes[3], **credentials)
    peer.request("auth.disable_two_factor", 422, path, current_password=password, code=codes[4])
    if "--release" not in sys.argv:
        visitor.request("auth.request_password_reset", 303, "/recover", email=email)
        reset, = mail_codes(app)
        password = secrets.token_hex(16)
        credentials.update(password=password)
        visitor.request("auth.reset_password", 303, "/recover", code=reset, password=password)
        visitor.request("auth.sign_in_email", 422, **credentials)
        peer.request()
        peer.request("auth.sign_in_email", 303, code=replacement[1], **credentials)
    peer.request("auth.disable_two_factor", 303, path, current_password=password, code=replacement[0])
    visitor.request("auth.sign_in_email", 303, **credentials)
    page.close()


if __name__ == "__main__":
    release = "--release" in sys.argv
    settings = {"ZIDREN_AUTH_API": "email"}
    if release:
        settings["ZIDREN_2FA_KEY"] = secrets.token_hex(32)
    run_accounts_test(check, release=release, settings=settings)
    print("Authenticator setup, TOTP, replay, session isolation, JSON login and recovery passed.")
