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


def check_http(page, base):
    page.goto(base + "/http")
    expect(page.locator("aside strong")).to_have_text("GET · 200")
    page.evaluate("window.original = document")
    title = page.get_by_label("Draft title")
    title.fill("Release <one>")
    for method in ["GET", "POST", "PUT", "PATCH", "DELETE"]:
        page.get_by_role("button", name=method, exact=True).click()
        expect(page.locator("aside strong")).to_have_text(f"{method} · {201 if method == 'POST' else 200}")
        expected = {"GET": "Launch day", "DELETE": "Draft removed"}.get(method, "Release <one>")
        expect(page.locator("aside output")).to_have_text(expected)
    title.fill("")
    page.get_by_text("PATCH", exact=True).click()
    expect(page.get_by_role("alert")).to_have_text("422 · Enter a title with 1 to 80 characters.")
    assert page.evaluate("window.original === document")


def check_people(page, base):
    endpoint = base + "/api/people?q=Ada"
    result = page.request.get(endpoint)
    assert result.status == 200 and result.headers["x-zidren-csrf"]
    assert result.json() == [{"id": 1, "name": "Ada Kim", "team": "Design"}]
    head = page.request.head(endpoint)
    assert head.status == 200 and head.body() == b""
    errors, requests = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: requests.append(r.url) if "/api/people?" in r.url else None)
    page.goto(base + "/people")
    page.evaluate("window.original = document")
    names = page.locator("article strong")
    expect(names).to_have_text(["Ada Kim", "Leon Rossi", "Mira Chen", "Noah Silva"])
    search = page.get_by_role("searchbox")
    search.fill("Eng")
    expect(page.get_by_role("status")).to_be_visible()
    search.fill("Engineering")
    expect(names).to_have_text(["Leon Rossi", "Noah Silva"])
    assert requests == [base + "/api/people?q=", base + "/api/people?q=Engineering"], requests
    search.fill("a & b=#?/+")
    expect(page.get_by_text("No matching people.")).to_be_visible()
    assert requests[-1].endswith("q=a%20%26%20b%3D%23%3F%2F%2B"), requests
    search.fill("Engineering")
    expect(names).to_have_count(2)
    assert len(requests) == 3
    search.fill("a" * 41)
    expect(page.get_by_role("alert")).to_have_text("Use up to 40 characters.")
    expect(names).to_have_count(0)
    search.fill("Ada")
    expect(names).to_have_text(["Ada Kim"])
    page.route("**/api/people?q=Mira", lambda route: route.fulfill(
        status=503, json={"error": "Temporarily unavailable"}), times=1)
    search.fill("Mira")
    expect(page.get_by_role("alert")).to_have_text("Temporarily unavailable")
    page.get_by_text("Retry").click()
    expect(names).to_have_text(["Mira Chen"])
    expect(page.get_by_role("alert")).to_have_count(0)
    assert page.evaluate("window.original === document")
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
            check_people(browser.new_page(), f"http://127.0.0.1:{port}")
            check_http(browser.new_page(), f"http://127.0.0.1:{port}")
            browser.close()
    print("Middleware, forms, shared state, typed requests and live search passed.")
