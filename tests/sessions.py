"""Use the accounts demo to verify session isolation and in-place revocation."""
import hashlib
import secrets
import sys

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from studio import Browser


def check(_app, port, browser):
    root = f"http://127.0.0.1:{port}"
    email = "test@example.invalid"
    password = secrets.token_hex(16)
    owner, second, third, stranger, visitor = [Browser(port) for _ in range(5)]
    for client in owner, second, third, stranger, visitor:
        client.request()
    owner.request("auth.sign_up_email", 303, "/register", email=email, password=password)
    stranger.request("auth.sign_up_email", 303, "/register", email="other@example.invalid", password=password)
    for client in second, third:
        client.request("auth.sign_in_email", 303, email=email, password=password)
    visitor.request("auth.revoke_other_sessions", 403, "/sessions")
    owner.request("auth.revoke_other_sessions", 403, "/")

    page = browser.new_page(user_agent="Mozilla/5.0 (Android) Chrome/133.0 Safari/537.36 private-marker")
    page.set_default_timeout(6000)
    page.goto(root)
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(password)
    page.get_by_role("button", name="Sign in").click()
    page.get_by_text("Manage sessions").click()
    rows = page.locator("article")
    expect(rows).to_have_count(4)
    expect(rows.first).to_contain_text("Chrome on Android")
    expect(rows.first).to_contain_text("This session")
    expect(rows.first.locator("button")).to_have_count(0)
    page.evaluate("window.original = document")
    html = page.content()
    assert "private-marker" not in html
    for client in owner, second, third:
        token = client.cookie.split("=", 1)[1]
        assert token not in html and hashlib.sha256(token.encode()).hexdigest() not in html
    public_id = rows.nth(1).locator('input[name="id"]').input_value()
    assert public_id not in stranger.request(path="/sessions")
    stranger.request("auth.revoke_session", 422, "/sessions", id=public_id)
    stranger.request("auth.revoke_other_sessions", 303, "/sessions")
    owner.request("auth.revoke_other_sessions", 403, "/sessions", _csrf=stranger.csrf)
    rows.nth(1).get_by_text("End session").click()
    expect(rows).to_have_count(3)
    expect(page.get_by_role("status")).to_have_text("Session revoked.")
    assert sum(email in client.request() for client in (owner, second, third)) == 2
    page.get_by_text("End all other sessions").click()
    expect(rows).to_have_count(1)
    expect(page.get_by_role("status")).to_have_text("Signed out of all other sessions.")
    assert page.evaluate("window.original === document")
    for client in owner, second, third:
        assert email not in client.request()
    assert "other@example.invalid" in stranger.request()
    page.reload()
    expect(rows).to_have_count(1)
    expect(rows.first).to_contain_text("This session")
    page.close()


if __name__ == "__main__":
    run_accounts_test(check, release="--release" in sys.argv)
    print("Session list, account isolation and individual and bulk revocation passed.")
