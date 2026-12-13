"""Verify query values reach a Rust loader and remain shareable after navigation."""
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from studio import serve


def check(browser, url, javascript):
    page = browser.new_page(java_script_enabled=javascript, viewport={"width": 390, "height": 800})
    page.set_default_timeout(5000)
    page.goto(url)
    expect(page.locator("article")).to_have_count(6)
    if javascript:
        page.evaluate("window.originalDocument = document")
    page.get_by_label("Search apps").fill("team")
    page.get_by_label("Productivity").check()
    page.get_by_label("Sales").check()
    page.get_by_role("button", name="Search").click()
    expect(page.locator("h2")).to_have_text(["Studio", "Minute", "Pilot"])
    assert page.url == url + "?q=team&tag=Productivity&tag=Sales"
    if javascript:
        assert page.evaluate("window.originalDocument === document")
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_text("Reset").click()
    expect(page.locator("article")).to_have_count(6)
    page.go_back()
    expect(page.get_by_label("Sales")).to_be_checked()
    expect(page.locator("article")).to_have_count(3)
    page.reload()
    expect(page.get_by_label("Search apps")).to_have_value("team")
    expect(page.locator("article")).to_have_count(3)
    page.close()


if __name__ == "__main__":
    binary = Path("examples/catalog/dist/zidren-app" + (".exe" if os.name == "nt" else "")).resolve()
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        env = dict(os.environ, HOST="127.0.0.1", PORT="0", ZIDREN_HTTPS="0",
                   ZIDREN_DB=str(Path(tmp) / "catalog.sqlite3"))
        subprocess.run([binary, "migrate"], env=env, check=True)
        with serve(binary, env) as port:
            browser = pw.chromium.launch()
            for enabled in (True, False):
                check(browser, f"http://127.0.0.1:{port}/", enabled)
            browser.close()
    print("Rust search, repeated query keys and browser history passed with and without JS.")
