"""Run after building examples/auth with zidren dev. All mail stays in a temporary project."""
import os
import secrets
import shutil
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from recovery import codes
from studio import Browser, serve


def check(app, port, browser):
    email = "test@example.invalid"
    old, new = secrets.token_hex(16), secrets.token_hex(16)
    owner, other = Browser(port), Browser(port)
    for client in owner, other:
        client.request()
    owner.request("auth.sign_up_email", 303, "/register", email=email, password=old)
    owner.request("auth.request_password_reset", 403, "/recover", email=email)
    other.request("auth.request_verification", 403)
    other.request("auth.request_password_reset", 403, "/", email=email)
    owner.request("auth.request_verification", 303)
    first, = codes(app)
    other.request("auth.reset_password", 422, "/recover", code=first, password=new)
    page = browser.new_page()
    page.set_default_timeout(6000)
    page.goto(f"http://127.0.0.1:{port}/")
    page.evaluate("window.original = document")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(old)
    page.get_by_role("button", name="Sign in").click()
    page.get_by_text("Send verification code").click()
    expect(page.get_by_role("status")).to_contain_text("Check your inbox")
    verify, = set(codes(app)) - {first}
    assert verify not in page.content()
    owner.request("auth.verify_email", 422, code=first)
    page.get_by_label("Verification code").fill(verify)
    page.get_by_role("button", name="Verify email").click()
    expect(page.get_by_text("Verified address")).to_be_visible()
    owner.request("auth.verify_email", 422, code=verify)
    page.get_by_text("Sign out").click()
    page.get_by_text("Forgot password?").click()
    expect(page.locator("h1")).to_have_text("Reset password")
    unknown = other.request("auth.request_password_reset", 303, "/recover", email="missing@example.invalid")
    assert set(codes(app)) == {first, verify}
    assert unknown == other.request("auth.request_password_reset", 303, "/recover", email=email)
    reset, = set(codes(app)) - {first, verify}
    assert reset not in unknown
    page.get_by_label("Reset code").fill(reset)
    page.get_by_label("New password").fill(new)
    page.get_by_label("Confirm password").fill(old)
    page.get_by_text("Update password").click()
    expect(page.get_by_role("alert")).to_have_text("Passwords do not match.")
    page.get_by_label("Confirm password").fill(new)
    page.get_by_text("Update password").click()
    expect(page.get_by_role("status")).to_contain_text("Password updated")
    expect(page.get_by_label("Reset code")).to_have_value("")
    assert page.evaluate("window.original === document")
    assert "Welcome back" not in owner.request()
    other.request("auth.reset_password", 422, "/recover", code=reset, password=old)
    other.request("auth.sign_in_email", 422, email=email, password=old)
    assert "Verified address" in other.request("auth.sign_in_email", 303, email=email, password=new)


def run_accounts_test(test, *, release=False, settings=None):
    source = Path("examples/auth")
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        app = Path(tmp) / "accounts"
        shutil.copytree(source, app, ignore=shutil.ignore_patterns(".zidren", "dist"))
        binary = app / name
        shutil.copy2(source / ("dist" if release else ".zidren/dev/target/debug") / name, binary)
        env = {k: v for k, v in os.environ.items() if not k.startswith("ZIDREN_")}
        env.update(PORT="0", HOST="127.0.0.1", ZIDREN_DB=str(app / "test.sqlite3"))
        env.update(settings or {})
        if release:
            subprocess.run([binary, "migrate"], env=env, cwd=app, check=True)
        with serve(binary, env) as port:
            browser = pw.chromium.launch()
            test(app, port, browser)
            browser.close()


if __name__ == "__main__":
    run_accounts_test(check)
    print("Built-in verification, recovery, local mail and revocation passed.")
