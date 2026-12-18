"""Run against the Summit example on a local native server, Wrangler or Vercel dev."""

import sys
from urllib.parse import urlsplit

from playwright.sync_api import expect, sync_playwright


def check(page, base):
    errors = []
    page.on("pageerror", lambda exc: errors.append(str(exc)))
    page.goto(base + "/")
    expect(page).to_have_title("Program · Fieldwork Summit")
    talks = page.locator("article")
    expect(talks).to_have_count(5)
    search = page.get_by_label("Search program")
    search.fill("rust")
    expect(talks).to_have_count(2)
    search.fill("x" * 61)
    expect(page.get_by_role("alert")).to_have_text("Use up to 60 characters.")
    search.fill("no matches")
    expect(page.get_by_text("No matching talks.")).to_be_visible()
    search.fill("Type & identity")
    expect(talks).to_have_count(1)
    expect(talks).to_contain_text("René André")
    talks.get_by_role("link").click()
    expect(page.get_by_role("heading", level=1)).to_have_text("Studio")
    expect(page.get_by_text("First floor · 48 seats")).to_be_visible()
    page.reload()
    expect(page.get_by_text("First floor · 48 seats")).to_be_visible()
    page.get_by_role("link", name="Guide").click()
    expect(page.get_by_text("Visitor guide")).to_be_visible()
    page.get_by_role("link", name="Hall", exact=True).click()
    expect(page.get_by_text("Ground floor · 240 seats")).to_be_visible()

    page.get_by_role("link", name="Passes").click()
    count = page.get_by_role("spinbutton")
    expect(count).to_have_value("2")
    count.fill("13")
    submit = page.get_by_role("button", name="Calculate total")
    submit.click()
    expect(page.get_by_role("alert")).to_have_text("Choose 1 to 12 passes.")
    count.fill("4")
    page.get_by_role("checkbox").check()
    with page.expect_response("**/api/passes") as reply:
        submit.click()
    assert reply.value.status == 201, (reply.value.status, reply.value.text())
    expect(page.locator("output")).to_have_text("Total: 380 EUR · Saved 40 EUR")

    page.get_by_role("link", name="Badge").click()
    expect(page.locator("output")).to_have_text("Guest")
    name = page.get_by_label("Display name")
    name.fill("  ")
    page.get_by_role("button", name="Preview").click()
    expect(page.get_by_role("alert")).to_have_text("Enter a name of up to 40 characters.")
    name.fill("  Ada <b>Kim</b>  ")
    page.get_by_role("button", name="Preview").click()
    expect(page.locator("output")).to_have_text("Ada <b>Kim</b>")
    expect(page.locator("output b")).to_have_count(0)
    page.get_by_role("button", name="Clear").click()
    expect(page.locator("output")).to_have_count(0)

    api = page.request
    assert api.get(base + "/api/rooms/missing").status == 404
    assert api.post(base + "/api/passes", data={"passes": 1, "workshop": False}).status == 403
    token = api.get(base + "/_zidren/csrf", headers={"X-Zidren-Request": "1"}).json()["csrf"]
    headers = {"X-Zidren-CSRF": token}
    for send in [api.put, api.patch]:
        response = send(base + "/api/badge", data={"name": "  Ada  "}, headers=headers)
        assert response.status == 200 and response.json()["name"] == "Ada"
    assert api.post(base + "/api/passes", data={"passes": 3}, headers=headers).status == 422
    page.set_viewport_size({"width": 375, "height": 812})
    page.goto(base + "/")
    expect(talks).to_have_count(5)
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    missing = page.goto(base + "/missing-page")
    assert missing.status == 404
    expect(page.get_by_text("Off the program")).to_be_visible()
    sitemap = page.goto(base + "/sitemap.xml").text()
    assert "/rooms/studio/" in sitemap and "/rooms/hall/" in sitemap
    assert "/api/" not in sitemap
    assert "https://summit.example/sitemap.xml" in page.goto(base + "/robots.txt").text()
    assert not errors, errors


if __name__ == "__main__":
    target = sys.argv[1].rstrip("/") if len(sys.argv) > 1 else "http://127.0.0.1:3178"
    if urlsplit(target).hostname not in ("localhost", "127.0.0.1", "::1"):
        raise SystemExit("Use a local Summit instance for these write requests.")
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        check(browser.new_page(), target)
        browser.close()
    print("Summit browser and API checks passed.")
