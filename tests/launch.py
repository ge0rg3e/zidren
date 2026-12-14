"""Verify the standalone Launch demo against a disposable database."""
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def check(page, base):
    errors = []
    requests = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("request", lambda r: requests.append((r.method, r.url)))
    page.goto(base)
    page.evaluate("window.original = document")
    expect(page.locator("main > span")).to_contain_text("Ready")
    expect(page.locator(".price")).to_have_text("$12 per seat")
    page.get_by_text("Use cached price").click()
    assert requests.count(("GET", base + "/api/estimate")) == 1
    seats = page.get_by_label("Seats (USD)")
    expect(seats).to_have_value("3")
    seats.fill("8")
    expect(page.locator("section > p")).to_have_text("8 seats · Large team", use_inner_text=True)
    quote = page.get_by_role("button", name="Get quote")
    quote.click()
    expect(page.locator("section output")).to_have_text("Total · 96 USD")
    seats.fill("0")
    quote.click()
    expect(page.locator("section [role=alert]:visible")).to_have_text("Choose 1 to 100 seats.")
    page.get_by_text("Refresh price").click()
    expect(page.locator(".price")).to_be_visible()
    assert requests.count(("GET", base + "/api/estimate")) == 2
    page.get_by_text("Clear price").click()
    expect(page.get_by_text("Price cleared")).to_be_visible()
    page.get_by_text("Use cached price").click()
    expect(page.locator(".price")).to_have_text("$12 per seat")
    assert requests.count(("GET", base + "/api/estimate")) == 3
    seats.fill("9")
    page.get_by_text("View seat summary").click()
    expect(page.get_by_text("9 seats selected")).to_be_visible()
    page.get_by_text("Back to planner").click()
    expect(seats).to_have_value("9")
    expect(page.locator(".price")).to_have_text("$12 per seat")
    review = page.get_by_role("button", name="Review")
    review.click()
    expect(page.locator("form small")).to_have_text(["This field is required.", "Choose between 1 and 2 values."])
    page.get_by_label("Project").fill("Ship <it>")
    page.get_by_label("Web").check()
    page.get_by_label("Mobile").check()
    review.click()
    expect(page.locator("form output")).to_have_text("Ship <it> · Web + Mobile")
    assert page.evaluate("window.original === document")
    assert page.request.get(base + "/private").status == 403
    assert page.request.get(base + "/_zidren/csrf").status == 403
    endpoint = base + "/api/estimate"
    assert page.request.post(endpoint, data={"seats": 3}).status == 403
    csrf = page.request.get(endpoint).headers["x-zidren-csrf"]
    for data in [{"seats": "3"}, {"seats": 3, "extra": 1}, {}]:
        assert page.request.post(endpoint, data=data, headers={"x-zidren-csrf": csrf}).status == 422
    for _ in range(4):
        assert page.request.post(endpoint, data={"seats": 3}, headers={"x-zidren-csrf": csrf}).status == 201
    assert page.request.post(endpoint, data={"seats": 3}, headers={"x-zidren-csrf": csrf}).status == 429
    assert not errors, errors


if __name__ == "__main__":
    binary = Path("examples/launch/dist", "zidren-app.exe" if os.name == "nt" else "zidren-app").resolve()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        os.environ["ZIDREN_DB"] = str(Path(tmp) / "test.sqlite3")
        os.environ.pop("ZIDREN_DATABASE_URL", None)
        subprocess.run([binary, "migrate"], cwd=tmp, check=True)
        with serve([binary], tmp) as port:
            browser = pw.chromium.launch()
            check(browser.new_page(), f"http://127.0.0.1:{port}")
            browser.close()
    print("Middleware, forms, shared state and typed requests passed.")
