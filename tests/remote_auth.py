"""Exercise the release Accounts binary on a disposable ZIDREN_ORM_TEST_URL."""
import os
import secrets
import shutil
import socket
import subprocess
import tempfile
import time
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from studio import Browser, serve
from two_factor import otp


def check(binary, env, browser):
    email = secrets.token_hex(12) + "@example.invalid"
    password = secrets.token_hex(16)
    with serve(binary, env) as port:
        page = browser.new_page()
        page.set_default_timeout(12000)
        cdp = page.context.new_cdp_session(page)
        cdp.send("WebAuthn.enable")
        cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
            "protocol": "ctap2", "transport": "internal", "hasResidentKey": True,
            "hasUserVerification": True, "isUserVerified": True,
            "automaticPresenceSimulation": True
        }})
        page.goto(f"http://localhost:{port}/register")
        page.get_by_label("Email").fill(email)
        page.get_by_label("Password").fill(password)
        page.get_by_text("Register", exact=True).click()
        page.get_by_text("Manage passkeys").click()
        page.get_by_label("Passkey name").fill("Test laptop")
        page.get_by_label("Current password").fill(password)
        page.get_by_text("Add passkey").click()
        expect(page.get_by_role("status")).to_have_text("Passkey added.")
        page.get_by_text("Back to account").click()
        page.get_by_text("Sign out", exact=True).click()
        page.get_by_text("Continue with a passkey").click()
        expect(page.get_by_text("Welcome back")).to_be_visible()
        page.get_by_text("Two-factor authentication").click()
        page.get_by_label("Current password").fill(password)
        page.get_by_text("Set up authenticator").click()
        secret = page.locator(".secret").inner_text()
        page.get_by_label("Authenticator code").fill(otp(secret, int(time.time()) // 30))
        page.get_by_text("Turn on 2FA").click()
        expect(page.locator(".recovery code")).to_have_count(8)
        codes = page.locator(".recovery code").all_text_contents()

    bad = dict(env, ZIDREN_2FA_KEY=secrets.token_hex(32))
    result = subprocess.run([binary], env=bad, capture_output=True, timeout=15)
    assert result.returncode and b"ZIDREN_2FA_KEY" in result.stderr
    with serve(binary, env) as port:
        page.reload()
        expect(page.get_by_text("Two-factor authentication is on.")).to_be_visible()
        client = Browser(port)
        client.request()
        credentials = dict(email=email, password=password)
        client.request("auth.sign_in_email", 422, **credentials)
        client.request("auth.sign_in_email", 303, code=codes[0], **credentials)
        client.request("auth.disable_two_factor", 422, "/two-factor",
                       current_password=password, code=codes[0])
        client.request("auth.disable_two_factor", 303, "/two-factor",
                       current_password=password, code=codes[1])
        page.close()


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        binary = Path(tmp) / name
        shutil.copy2(Path("examples/auth/dist") / name, binary)
        env = {k: v for k, v in os.environ.items() if not k.startswith("ZIDREN_")}
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        db = Path(tmp) / "unexpected.sqlite3"
        env.update(PORT=str(port), HOST="127.0.0.1", ZIDREN_DB=str(db),
                   ZIDREN_AUTH_STORAGE="orm", ZIDREN_PASSKEY_ORIGIN=f"http://localhost:{port}",
                   ZIDREN_2FA_KEY=secrets.token_hex(32))
        invalid = subprocess.run([binary, "migrate"], env=env, capture_output=True)
        assert invalid.returncode and b"ZIDREN_AUTH_STORAGE" in invalid.stderr
        env["ZIDREN_DATABASE_URL"] = os.environ["ZIDREN_ORM_TEST_URL"]
        subprocess.run([binary, "migrate"], env=env, check=True)
        browser = pw.chromium.launch()
        check(binary, env, browser)
        browser.close()
        assert not db.exists()
    print("Remote passkeys, 2FA, session persistence and recovery code checks passed.")


if __name__ == "__main__":
    main()
