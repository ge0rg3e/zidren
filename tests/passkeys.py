"""Run with the Accounts demo built in dev or release mode."""
import json
import secrets
import socket
import sqlite3
import sys
import time
from contextlib import closing
from urllib.parse import parse_qs

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes as mail_codes
from studio import Browser
from two_factor import otp


def check(app, port, browser):
    root = f"http://localhost:{port}"
    email = "passkey@example.invalid"
    password = secrets.token_hex(16)
    page = browser.new_page(viewport={"width": 375, "height": 780})
    page.set_default_timeout(10000)
    cdp = page.context.new_cdp_session(page)
    cdp.send("WebAuthn.enable")
    cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
        "protocol": "ctap2", "transport": "internal", "hasResidentKey": True,
        "hasUserVerification": True, "isUserVerified": True,
        "automaticPresenceSimulation": True
    }})
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(root + "/register")
    page.evaluate("window.original = document")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(password)
    page.get_by_text("Register", exact=True).click()
    page.get_by_text("Manage passkeys").click()
    page.get_by_label("Passkey name").fill("Personal laptop")
    page.get_by_label("Current password").fill("wrong")
    page.get_by_text("Add passkey").click()
    expect(page.get_by_role("alert")).to_have_text("Incorrect current password.")
    page.get_by_label("Current password").fill(password)
    page.get_by_text("Add passkey").click()
    expect(page.get_by_role("status")).to_have_text("Passkey added.")
    expect(page.locator("article strong")).to_have_text("Personal laptop")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    assert page.evaluate("document === window.original")
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        public_id, = db.execute("SELECT public_id FROM zidren_passkeys").fetchone()
        assert not db.execute("SELECT * FROM zidren_passkey_challenges").fetchall()
    other = Browser(port)
    other.request()
    other.request("auth.sign_up_email", 303, "/register", email="other@example.invalid", password=password)
    other.request("auth.remove_passkey", 403, "/passkeys", id=public_id, current_password=password)

    def sign_out():
        page.get_by_text("Back to account").click()
        page.get_by_text("Sign out", exact=True).click()
        expect(page.get_by_text("Continue with a passkey")).to_be_visible()

    def login(code=None):
        if code:
            page.locator("summary").click()
            page.get_by_label("2FA code for passkey").fill(code)
        page.get_by_text("Continue with a passkey").click()

    sign_out()
    # Test the same routes used by the runtime. Never pass a private key to the server.
    headers = {"Origin": root, "X-Zidren-Action": "1"}
    csrf = page.locator('input[name="_csrf"]').first.input_value()
    fields = {"_action": "auth.sign_in_passkey", "_csrf": csrf}

    def post(data, status, origin=root, url=root):
        response = page.request.post(url, headers={**headers, "Origin": origin}, form={**fields, **data})
        assert response.status == status, (status, response.status)
        if status == 200:
            assert "no-store" in response.headers["cache-control"]
            return response.json()["passkey"]

    post({"_csrf": "bad"}, 403)
    post({}, 403, origin="https://elsewhere.invalid")
    post({}, 403, url=root + "/passkeys")
    opts = post({}, 200)
    assert opts["rpId"] == "localhost" and opts["userVerification"] == "required"
    assert email not in json.dumps(opts)
    post({"credential": "{}"}, 422)
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        assert not db.execute("SELECT * FROM zidren_passkey_challenges").fetchall()
    options = post({}, 200)
    expired = page.evaluate("""async options => {
        const publicKey = PublicKeyCredential.parseRequestOptionsFromJSON(options);
        return JSON.stringify((await navigator.credentials.get({publicKey})).toJSON());
    }""", options)
    with closing(sqlite3.connect(app / "test.sqlite3")) as db:
        db.execute("UPDATE zidren_passkey_challenges SET expires=0")
        db.commit()
    post({"credential": expired}, 422)
    submissions = []
    page.on("request", lambda r: submissions.append(parse_qs(r.post_data)) if r.post_data else None)
    login()
    expect(page.get_by_text("Welcome back")).to_be_visible()
    assert page.evaluate("document === window.original")
    assert len(submissions) == 2 and "credential" in submissions[1]
    assert "password" not in submissions[1]
    proof = submissions[1]["credential"][0]

    page.get_by_text("Two-factor authentication").click()
    page.get_by_label("Current password").fill(password)
    page.get_by_text("Set up authenticator").click()
    secret = page.locator(".secret").inner_text()
    page.get_by_label("Authenticator code").fill(otp(secret, int(time.time()) // 30))
    page.get_by_text("Turn on 2FA").click()
    expect(page.locator(".recovery code")).to_have_count(8)
    codes = page.locator(".recovery code").all_text_contents()
    sign_out()
    fields["_csrf"] = page.locator('input[name="_csrf"]').first.input_value()
    post({}, 200)
    post({"credential": proof, "code": codes[0]}, 422)
    login()
    expect(page.get_by_role("alert")).to_contain_text("authenticator code")
    login(codes[0])
    expect(page.get_by_text("Welcome back")).to_be_visible()
    page.get_by_text("Manage passkeys").click()
    page.get_by_text("Remove passkey").click()
    form = page.locator("article form")
    form.get_by_label("Current password").fill(password)
    form.get_by_label("Authenticator or recovery code").fill(codes[0])
    form.get_by_text("Confirm removal").click()
    expect(page.get_by_role("alert")).to_contain_text("authenticator code")
    form.get_by_label("Authenticator or recovery code").fill(codes[1])
    form.get_by_text("Confirm removal").click()
    expect(page.get_by_role("status")).to_have_text("Passkey removed.")
    expect(page.locator("article")).to_have_count(0)
    sign_out()
    login()
    expect(page.get_by_role("alert")).to_contain_text("Could not verify")
    if not release:
        page.get_by_label("Email").fill(email)
        page.get_by_label("Password", exact=True).fill(password)
        page.get_by_label("Authenticator or recovery code", exact=True).fill(codes[2])
        page.get_by_role("button", name="Sign in", exact=True).click()
        page.get_by_text("Manage passkeys").click()
        page.get_by_label("Passkey name").fill("Replacement")
        page.get_by_label("Current password").fill(password)
        page.get_by_label("Authenticator or recovery code").fill(codes[2])
        page.get_by_text("Add passkey").click()
        expect(page.get_by_role("alert")).to_contain_text("authenticator code")
        page.get_by_label("Authenticator or recovery code").fill(codes[3])
        page.get_by_text("Add passkey").click()
        expect(page.get_by_role("status")).to_have_text("Passkey added.")
        recovery = Browser(port)
        recovery.request()
        recovery.request("auth.request_password_reset", 303, "/recover", email=email)
        reset, = mail_codes(app)
        recovery.request("auth.reset_password", 303, "/recover", code=reset, password=secrets.token_hex(16))
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            assert not db.execute("SELECT * FROM zidren_passkeys").fetchall()
            assert db.execute("SELECT count(*) FROM zidren_totp").fetchone() == (1,)
    assert not errors, errors
    page.close()


if __name__ == "__main__":
    release = "--release" in sys.argv
    settings = {}
    if release:
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        settings.update(PORT=str(port), ZIDREN_PASSKEY_ORIGIN=f"http://localhost:{port}",
                        ZIDREN_2FA_KEY=secrets.token_hex(32))
    run_accounts_test(check, release=release, settings=settings)
    print("Passkey enrollment, passwordless sign-in, challenge checks, 2FA and revocation passed.")
