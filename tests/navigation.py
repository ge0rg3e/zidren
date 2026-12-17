"""Exercise navigation with both optimized apps and a temporary development site."""
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve
from studio import serve as serve_studio


def check_playground(browser, port):
    page = browser.new_page(viewport={"width": 720, "height": 460})
    page.set_default_timeout(5000)
    errors, documents, visits = [], [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: documents.append(r.url) if r.is_navigation_request() else None)
    page.on("response", lambda r: visits.append(r) if r.headers.get("x-zidren-navigation") else None)
    origin = f"http://127.0.0.1:{port}"
    page.goto(origin)
    page.evaluate("""() => {
        window.originalDocument = document;
        window.routes = [];
        document.addEventListener("zidren:navigate", () => {
            routes.push([location.pathname, document.querySelector("h1").textContent]);
        });
    }""")
    page.locator("a.demo").click()
    expect(page.locator("h1")).to_have_text("Plan calculator")
    expect(page.locator("main")).to_be_focused()
    assert page.evaluate("routes") == [["/pricing", "Plan calculator"]]
    expect(page.locator("article").first).to_have_css("border-radius", "20px")
    page.get_by_label("Add one seat").first.click()
    expect(page.locator("output").first).to_have_text("4")
    page.evaluate("window.scrollTo(0, 340)")
    before = page.evaluate("scrollY")
    assert before > 0
    # Dispatch without Playwright scrolling the link back into view.
    page.locator("header a[href='/guide/cli']").evaluate("node => node.click()")
    expect(page.locator("h1")).to_have_text("Command line")
    expect(page.locator("main")).to_have_css("max-width", "750px")
    assert page.evaluate("scrollY") == 0
    page.go_back()
    expect(page.locator("h1")).to_have_text("Plan calculator")
    assert page.evaluate("routes.length") == 3
    assert page.evaluate("scrollY") == before
    page.go_forward()
    expect(page.locator("h1")).to_have_text("Command line")
    # Two routes share the same sheet. A late response cannot replace the winner.
    blocked = []
    page.route("**/guide/start", lambda route: blocked.append(route))
    with page.expect_request("**/guide/start"):
        page.locator('header a[href="/guide/start"]').click()
    page.locator('header a[href="/guide/routing"]').click()
    expect(page.locator("h1")).to_have_text("Dynamic routes")
    assert blocked
    blocked.pop().abort()
    expect(page.locator("html")).not_to_have_attribute("aria-busy", "true")
    page.get_by_text("Back to home", exact=False).click()
    expect(page.locator("h1")).to_contain_text("Hello, Zidren")
    assert page.evaluate("document === window.originalDocument")
    assert len(documents) == 1, documents
    assert len(visits) >= 6, len(visits)
    for response in visits:
        assert response.request.headers.get("x-zidren-navigation") == "1"
        assert "no-store" in response.headers["cache-control"]
        assert "x-zidren-navigation" in response.headers["vary"].lower()
    assert not errors, errors
    page.close()


def check_studio(browser, port):
    url = f"http://127.0.0.1:{port}/"
    page = browser.new_page()
    page.set_default_timeout(6000)
    page.goto(url)
    page.evaluate("window.initialDocument = document")
    page.locator(".register summary").click()
    page.locator('.register [name=email]').fill("demo@example.invalid")
    page.locator('.register [name=password]').fill("test-password-for-navigation")
    page.get_by_role("button", name="Create account").click()
    expect(page.locator("main.workspace")).to_be_visible()
    page.get_by_role("link", name="Account", exact=True).click()
    expect(page.locator(".back")).to_have_text("Back to tasks")
    page.locator(".back").click()
    page.get_by_label("New task").fill("After navigation")
    page.get_by_label("New task").press("Enter")
    expect(page.get_by_text("After navigation")).to_be_visible()
    # Even if the user goes back during a slow POST, the next loader must
    # run after sign-out and see the rotated cookie.
    blocked = []
    page.route(url, lambda route: blocked.append(route))
    with page.expect_request(lambda r: r.method == "POST"):
        page.get_by_text("Sign out").click()
    page.go_back()
    expect(page.locator("html")).to_have_attribute("aria-busy", "true")
    assert blocked
    blocked.pop().continue_()
    expect(page.locator(".back")).to_have_text("Back to sign in")
    assert "demo@example.invalid" not in page.locator("body").inner_text()
    assert page.evaluate("window.initialDocument === document")
    page.close()


def check_development(browser, app):
    with serve(["zidren", "dev", "--port", "0"], app) as port:
        url = f"http://127.0.0.1:{port}/"
        page = browser.new_page()
        page.goto(url)
        page.evaluate("window.marker = 1")
        page.locator("a.demo").click()
        expect(page.locator("article").first).to_have_css("border-radius", "20px")
        assert page.evaluate("window.marker") == 1
        assert page.locator("head style:not([data-zidren-navigation])").count() == 1
        assert page.locator("head style[data-zidren-navigation]").count() == 1
        page.locator("main a").first.evaluate(
            """a => { a.setAttribute("data-reload", ""); a.click(); }"""
        )
        expect(page.locator("a.demo")).to_be_visible()
        assert page.evaluate("window.marker") is None
        page.close()
        basic = browser.new_page(java_script_enabled=False)
        basic.goto(url)
        basic.locator("a.demo").click()
        expect(basic.locator("h1")).to_have_text("Plan calculator")
        basic.close()


def main():
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        playground = Path("examples/playground/dist") / name
        with serve([playground.resolve()], playground.parent) as port:
            check_playground(browser, port)
        studio = (Path("examples/studio/dist") / name).resolve()
        env = dict(os.environ, ZIDREN_DB=str(Path(tmp) / "db.sqlite3"), HOST="127.0.0.1",
                   PORT="0", ZIDREN_HTTPS="0")
        for key in ("ZIDREN_SMTP_HOST", "ZIDREN_SMTP_USER", "ZIDREN_SMTP_PASSWORD", "ZIDREN_MAIL_FROM"):
            env.pop(key, None)
        subprocess.run([studio, "migrate"], env=env, check=True)
        with serve_studio(studio, env) as port:
            check_studio(browser, port)
        app = Path(tmp) / "app"
        subprocess.run(["zidren", "new", "app"], cwd=tmp, check=True)
        assert "navigation" not in (app / "zidren.toml").read_text()
        check_development(browser, app)
        with (app / "zidren.toml").open("a") as config:
            config.write("\nnavigation = false\n")
        with serve(["zidren", "dev", "--port", "0"], app) as port:
            page = browser.new_page()
            page.goto(f"http://127.0.0.1:{port}/")
            page.evaluate("window.marker = 1")
            page.locator("a.demo").click()
            expect(page.locator("h1")).to_have_text("Plan calculator")
            assert page.evaluate("window.marker") is None
            page.close()
        browser.close()
    print("Route styles, history, scroll, session freshness and HTML fallbacks passed.")


if __name__ == "__main__":
    main()
