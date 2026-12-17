"""Exercise opt-in navigation and scoped fallbacks."""
import tempfile
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
from smoke import serve


def test_navigation(browser, root):
    (root / "zidren.toml").write_text('name="Demo"\n[navigation_options]\nprefetch="hover"\ntransition_ms=75')
    routes = root / "app/routes"
    (routes / "docs").mkdir(parents=True)
    (routes / "page.zidren").write_text('<a href="/docs">Docs</a><a href="/slow" prefetch="none">Slow</a>')
    (routes / "docs/page.zidren").write_text("<main>Guide</main>")
    (routes / "docs/404.zidren").write_text("<main>Missing guide</main>")
    (routes / "loading.zidren").write_text("<p>Fetching</p>")
    with serve(["zidren", "dev", "--port", "0"], root) as port:
        page = browser.new_page()
        page.set_default_timeout(6000)
        base = f"http://127.0.0.1:{port}"
        visits = []
        page.on("request", lambda r: visits.append(r.url))
        page.goto(base)
        assert "75ms" in page.locator("head style").first.inner_text()
        with page.expect_response(base + "/docs"):
            page.get_by_text("Docs").hover()
        page.get_by_text("Docs").click()
        expect(page.locator("main")).to_have_text("Guide")
        assert visits.count(base + "/docs") == 1, visits
        assert page.request.get(base+"/docs/missing").status == 404
        assert "Missing guide" in page.request.get(base+"/docs/missing").text()
        page.go_back()
        page.get_by_text("Slow").hover()
        assert base + "/slow" not in visits
        page.route("**/slow", lambda route: None)
        page.get_by_text("Slow").click()
        expect(page.get_by_role("status")).to_have_text("Fetching")
        page.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        test_navigation(browser, Path(tmp))
        browser.close()
