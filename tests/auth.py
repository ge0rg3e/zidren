"""Exercise examples/auth without custom Rust handlers or JSON auth endpoints."""
import os
import secrets
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from studio import Browser, serve


def check(port, browser):
    email = "test@example.org"
    password = secrets.token_urlsafe(24)
    credentials = dict(email=email, password=password)
    native = Browser(port)
    html = native.request()
    assert "test-secret" not in html and "test-client" not in html
    assert "Continue with Google" in html
    native.request(path="/_zidren/auth/session", status=404)
    native.request("auth.sign_up_email", 403, **credentials)
    native.request("auth.sign_up_email", 403, path="/register", _csrf="", **credentials)
    native.request("auth.sign_in_email", 403, path="/register", **credentials)
    native.request("auth.sign_up_email", 422, path="/register", email=email, password="short")

    url = f"http://127.0.0.1:{port}"
    page = browser.new_page()
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    response = page.goto(url)
    assert response.headers["cache-control"] == "private, no-store"
    page.evaluate("window.original = document")
    expect(page.get_by_text("Continue with Google")).to_have_attribute("href", "/_zidren/auth/google")
    page.get_by_text("Create an account").click()
    expect(page.locator("h1")).to_have_text("Create an account")
    csrf = page.locator('[name="_csrf"]').input_value()
    forbidden = page.request.post(url + "/register", headers={"Origin": "https://other.invalid"},
                                  form=dict(_action="auth.sign_up_email", _csrf=csrf, **credentials))
    assert forbidden.status == 403
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(password)
    page.get_by_text("Register").click()
    identity = page.get_by_role("banner").get_by_text(email, exact=True)
    expect(identity).to_be_visible()
    assert csrf != page.locator('[name="_csrf"]').input_value()
    assert password not in page.content()
    assert "zidren_session" not in page.evaluate("document.cookie")
    assert email not in native.request()
    assert email in native.request("auth.sign_in_email", 303, **credentials)
    page.get_by_text("Sign out").click()
    page.get_by_text("Already have an account?").click()
    expect(page.locator("h1")).to_have_text("Sign in")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill("wrong")
    page.get_by_role("button", name="Sign in").click()
    expect(page.get_by_role("alert")).to_have_text("Invalid email or password.")
    page.get_by_label("Password").fill(password)
    page.get_by_role("button", name="Sign in").click()
    expect(identity).to_be_visible()
    assert email not in native.request("auth.sign_out", 303)
    assert page.evaluate("window.original === document")
    page.reload()
    expect(identity).to_be_visible()
    assert not errors, errors


def main():
    binary = Path("examples/auth/dist/zidren-app" + (".exe" if os.name == "nt" else "")).resolve()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        env = {k: v for k, v in os.environ.items() if not k.startswith("ZIDREN_")}
        env.update(ZIDREN_DB=str(Path(tmp) / "db.sqlite3"), HOST="127.0.0.1", PORT="0",
                   ZIDREN_AUTH_PROVIDERS="google", ZIDREN_AUTH_URL="http://127.0.0.1:3000",
                   ZIDREN_GOOGLE_CLIENT_ID="test-client", ZIDREN_GOOGLE_CLIENT_SECRET="test-secret")
        subprocess.run([binary, "migrate"], env=env, check=True)
        with serve(binary, env) as port:
            browser = pw.chromium.launch()
            check(port, browser)
            browser.close()
    print("Built-in forms, providers, CSRF, route permissions and independent sessions OK.")


if __name__ == "__main__":
    main()
