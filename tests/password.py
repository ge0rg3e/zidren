"""Verify password changes through an isolated copy of the accounts demo."""
import secrets
import sys

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes
from studio import Browser


def check(app, port, browser):
    root = f"http://127.0.0.1:{port}"
    email = "owner@example.invalid"
    old, new = secrets.token_hex(16), secrets.token_hex(16)
    owner, stranger, visitor = [Browser(port) for _ in range(3)]
    for client in owner, stranger, visitor:
        client.request()
    owner.request("auth.sign_up_email", 303, "/register", email=email, password=old)
    stranger.request("auth.sign_up_email", 303, "/register", email="other@example.invalid", password=old)
    fields = dict(current_password=old, new_password=new)
    action = "auth.change_password"
    visitor.request(action, 403, "/password", **fields)
    owner.request(action, 403, "/", **fields)
    owner.request(action, 403, "/password", _csrf=stranger.csrf, **fields)
    owner.request(action, 422, "/password", confirmation=old, **fields)
    owner.request(action, 422, "/password", current_password=old, new_password="short")
    owner.request(action, 422, "/password", current_password=old, new_password=old)
    if "--release" not in sys.argv:
        visitor.request("auth.request_password_reset", 303, "/recover", email=email)
        reset, = codes(app)

    page = browser.new_page(viewport={"width": 375, "height": 780})
    page.set_default_timeout(10000)
    page.goto(root)
    page.evaluate("window.original = document")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password").fill(old)
    page.get_by_role("button", name="Sign in").click()
    page.get_by_role("link", name="Change password").click()
    expect(page.locator("h1")).to_have_text("Change password")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    csrf = page.locator('[name="_csrf"]').input_value()
    cookie = page.context.cookies(root)[0]
    current = page.get_by_label("Current password")
    current.fill("incorrect")
    page.get_by_label("New password", exact=True).fill(new)
    page.get_by_label("Confirm new password").fill(new)
    submit = page.get_by_role("button", name="Change password")
    submit.click()
    expect(page.get_by_role("alert")).to_have_text("Incorrect current password.")
    assert email in owner.request()
    assert cookie["value"] == page.context.cookies(root)[0]["value"]
    current.fill(old)
    with page.expect_response(lambda r: r.request.method == "POST") as response:
        submit.click()
    expect(page.get_by_role("status")).to_contain_text("Password changed.")
    assert page.evaluate("window.original === document")
    assert old not in response.value.text() and new not in response.value.text()
    assert csrf != page.locator('[name="_csrf"]').input_value()
    assert cookie["value"] != page.context.cookies(root)[0]["value"]
    for field in page.locator('[type="password"]').all():
        expect(field).to_have_value("")
    stale = Browser(port)
    stale.cookie = cookie["name"] + "=" + cookie["value"]
    assert email not in stale.request() and email not in owner.request()
    assert "other@example.invalid" in stranger.request()
    page.get_by_text("Back to account").click()
    expect(page.get_by_text(email)).to_be_visible()
    if "--release" not in sys.argv:
        visitor.request("auth.reset_password", 422, "/recover", code=reset, password=old)
    visitor.request("auth.sign_in_email", 422, email=email, password=old)
    assert email in visitor.request("auth.sign_in_email", 303, email=email, password=new)
    # Native form submissions rotate the cookie and follow a redirect with a one-time notice.
    before = visitor.cookie
    html = visitor.request(action, 303, "/password", current_password=new, new_password=secrets.token_hex(16))
    assert "Password changed." in html and visitor.cookie != before
    assert "Password changed." not in visitor.request(path="/password")
    page.reload()
    expect(page.get_by_role("button", name="Sign in")).to_be_visible()


if __name__ == "__main__":
    run_accounts_test(check, release="--release" in sys.argv)
    print("Password change, session rotation, isolation and native submissions passed.")
