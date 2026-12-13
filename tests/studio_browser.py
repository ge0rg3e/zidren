"""Run the Studio action flow in Chromium against an isolated release build."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from studio import serve


def check(browser, url):
    page = browser.new_page(viewport={"width": 750, "height": 610})
    page.set_default_timeout(5000)
    errors, navigations, posts = [], [], []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.on("framenavigated", lambda frame: navigations.append(frame.url))
    page.on("request", lambda r: posts.append(r.resource_type) if r.method == "POST" else None)
    page.goto(url)
    page.evaluate("window.originalDocument = document")
    assert "/_zidren/runtime-" in page.locator("script").text_content()
    assert page.locator('link[rel="stylesheet"]').count() == 1
    assert page.locator(".welcome").evaluate("el => getComputedStyle(el).display") == "grid"
    page.get_by_text("Try the live demo").click()
    expect(page.locator("article")).to_have_count(5)
    page.locator("nav button").nth(1).click()
    expect(page.locator("article:visible")).to_have_count(3)
    assert posts == ["fetch"]

    draft = page.get_by_label("New task")
    draft.fill("Keep <this> draft")
    page.get_by_label("Category").select_option("Design")
    page.evaluate("window.composer = document.querySelector('.composer')")
    page.locator("article:visible .task").first.click()
    expect(page.get_by_text("3 of 5 complete")).to_be_visible()
    expect(page.locator("article:visible")).to_have_count(2)
    expect(draft).to_have_value("Keep <this> draft")
    expect(page.get_by_label("Category")).to_have_value("Design")
    assert page.evaluate("window.composer === document.querySelector('.composer')")

    draft.fill("   ")
    draft.press("Enter")
    expect(page.get_by_role("alert")).to_be_visible()
    expect(draft).to_have_value("   ")
    expect(draft).to_be_focused()
    draft.fill("Ship <b>UI</b>")
    draft.press("Enter")
    expect(page.get_by_role("alert")).to_have_count(0)
    expect(draft).to_have_value("")
    expect(draft).to_be_focused()
    row = page.locator("article").filter(has_text="Ship <b>UI</b>")
    expect(row).to_be_visible()
    expect(row.locator("b")).to_have_count(0)
    row.locator(".task").click()
    expect(row).to_be_hidden()
    page.locator("nav button").last.click()
    row.locator(".task").click()
    expect(row).to_be_hidden()
    page.locator("nav button").nth(1).click()
    expect(row).to_be_visible()
    row.locator("summary").click()
    row.get_by_text("Delete task").click()
    expect(row).to_have_count(0)
    expect(page.locator("article:visible")).to_have_count(2)
    page.locator("nav button").last.click()
    expect(page.locator("article:visible")).to_have_count(3)
    # A slow response must preserve later edits, even in the submitting form.
    blocked = []
    page.route(url, lambda route: blocked.append(route))
    draft.fill("Submit me")
    draft.press("Enter")
    expect(page.locator(".composer")).to_have_attribute("aria-busy", "true")
    draft.press("Enter")
    draft.fill("Newer edits")
    page.locator("nav button").first.click()
    assert len(blocked) == 1
    blocked.pop().continue_()
    expect(page.get_by_text("Submit me")).to_be_visible()
    expect(draft).to_have_value("Newer edits")
    expect(page.locator("article:visible")).to_have_count(6)
    page.unroute(url)

    # Losing a response must never replay a POST or navigate away.
    page.route(url, lambda route: route.abort(), times=1)
    draft.press("Enter")
    expect(page.get_by_role("alert")).to_contain_text("Could not confirm")
    expect(draft).to_have_value("Newer edits")
    expect(page.locator(".composer")).not_to_have_attribute("aria-busy", "true")

    page.get_by_text("Sign out").click()
    page.get_by_text("Try the live demo").click()
    expect(page.locator("article:visible")).to_have_count(5)
    expect(page.locator('nav [aria-pressed="true"]')).to_contain_text("All")
    assert page.evaluate("window.originalDocument === document")
    assert navigations == [url], navigations
    assert posts == ["fetch"] * 11, posts
    page.get_by_role("link", name="Account").click()
    expect(page).to_have_url(url + "account")
    expect(page.get_by_role("heading", name="Guest workspace")).to_be_visible()
    with page.expect_response(lambda r: r.request.method == "POST") as action:
        page.get_by_role("button", name="Sign out").click()
    assert action.value.json() == {"redirect": "/"}
    expect(page).to_have_url(url)
    expect(page.get_by_role("status")).to_have_text("You signed out.")
    expect(page.get_by_text("Try the live demo")).to_be_visible()
    assert posts == ["fetch"] * 12, posts
    assert page.evaluate("window.originalDocument === document")
    page.go_back()
    expect(page.get_by_role("heading", name="Reset password")).to_be_visible()
    page.go_forward()
    expect(page.get_by_text("Try the live demo")).to_be_visible()
    expect(page.get_by_role("status")).to_have_count(0)
    assert page.evaluate("window.originalDocument === document")
    assert not errors, errors
    page.close()


def check_keyed_rows(browser, url):
    page = browser.new_page(viewport={"width": 390, "height": 840})
    page.set_default_timeout(6000)
    page.goto(url)
    page.evaluate("window.originalDocument = document")
    page.get_by_text("Try the live demo").click()
    rows = page.locator("article")
    expect(rows).to_have_count(5)
    row = rows.filter(has_text="Invite the first five teams")
    row.locator("summary").click()
    editor = row.get_by_label("Task title")
    editor.fill("Draft for the first team")
    editor.evaluate("input => window.editor = input")
    row.locator("summary").click()
    row.locator(".task").click()
    expect(rows.nth(2)).to_contain_text("Invite the first five teams")
    composer = page.get_by_label("New task")
    composer.fill("Another task")
    composer.press("Enter")
    expect(rows).to_have_count(6)
    added = rows.filter(has_text="Another task")
    added.locator("summary").click()
    expect(added.get_by_label("Task title")).to_have_value("Another task")
    added.get_by_text("Delete task").click()
    expect(rows).to_have_count(5)
    row.locator("summary").click()
    expect(editor).to_have_value("Draft for the first team")
    assert editor.evaluate("input => input === window.editor")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    row.get_by_role("button", name="Save").click()
    saved = rows.filter(has_text="Draft for the first team")
    expect(saved.locator(".title")).to_have_text("Draft for the first team")
    saved.get_by_label("Task title").fill("Discard this")
    saved.get_by_role("button", name="Undo").click()
    expect(saved.get_by_label("Task title")).to_have_value("Draft for the first team")
    assert page.evaluate("document === window.originalDocument")
    page.close()


def check_auth_session(browser, url):
    page = browser.new_page()
    page.goto(url)
    session = """async () => {
        const response = await fetch('/_zidren/auth/session');
        if (!response.ok) throw Error(response.status);
        return response.json();
    }"""
    assert page.evaluate(session) is None
    page.get_by_role("button", name="Try the live demo").click()
    expect(page.locator("h1")).to_have_text("Tasks")
    assert page.evaluate(session)["guest"] is True
    assert "zidren_session" not in page.evaluate("document.cookie")
    status = page.evaluate("""async () => {
        const session = await fetch('/_zidren/auth/session');
        return (await fetch('/_zidren/auth/sign-out', {
            method: 'POST', body: '{}',
            headers: {'Content-Type':'application/json', 'X-Zidren-CSRF':session.headers.get('X-Zidren-CSRF')}
        })).status;
    }""")
    assert status == 200 and page.evaluate(session) is None
    page.reload()
    expect(page.get_by_role("button", name="Try the live demo")).to_be_visible()
    page.close()


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    binary = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("examples/studio/dist") / name
    binary = binary.resolve()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        env = dict(os.environ, ZIDREN_DB=str(Path(tmp) / "test.sqlite3"), PORT="0",
                   HOST="127.0.0.1", ZIDREN_HTTPS="0", ZIDREN_AUTH_API="session",
                   ZIDREN_AUTH_PROVIDERS="")
        for key in ("ZIDREN_SMTP_HOST", "ZIDREN_SMTP_USER", "ZIDREN_SMTP_PASSWORD", "ZIDREN_MAIL_FROM"):
            env.pop(key, None)
        subprocess.run([binary, "migrate"], env=env, check=True)
        with serve(binary, env) as port:
            browser = pw.chromium.launch()
            check(browser, f"http://127.0.0.1:{port}/")
            check_keyed_rows(browser, f"http://127.0.0.1:{port}/")
            check_auth_session(browser, f"http://127.0.0.1:{port}/")
            browser.close()
    print("Studio updated in place through login, edits, validation and logout.")


if __name__ == "__main__":
    main()
