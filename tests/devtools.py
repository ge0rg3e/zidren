"""Exercise the actual panel against a live app, adapting Chrome's eval transport."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
from smoke import serve


def main():
    root = Path(__file__).resolve().parents[1]
    with serve(["zidren", "dev", "--port", "0"], root / "examples/playground") as port, sync_playwright() as pw:
        browser = pw.chromium.launch()
        app = browser.new_page()
        panel = browser.new_page(viewport={"width": 1250, "height": 620})
        errors = []
        for page in [panel, app]:
            page.on("pageerror", lambda error: errors.append(str(error)))
        app.goto(f"http://127.0.0.1:{port}/pricing")
        assert app.evaluate("!!window.__zidrenDevtools?.snapshot"), errors
        panel.expose_function("evaluateTab", lambda js: app.evaluate(js))
        panel.add_init_script("""window.chrome = window.chrome || {};
          chrome.devtools = { inspectedWindow: {eval: (js, callback) =>
            evaluateTab(js).then(value => callback(value), error => callback(null, error))}};""")
        panel.goto((root / "extensions/zidren-devtools/panel.html").as_uri())
        plans = panel.locator('[role="treeitem"]').filter(has_text="<Plan")
        expect(plans).to_have_count(2)
        plans.last.click()
        expect(panel.locator("#props")).to_contain_text("Studio")
        app.wait_for_function("window.$n?.name === 'Plan'")
        expect(panel.locator("#events")).to_contain_text("click")
        seats = panel.locator("#state .field").filter(has_text="seats").locator(".edit")
        expect(seats).to_have_text("3")
        app.get_by_label("Add one seat").last.click()
        expect(seats).to_have_text("4")
        seats.dblclick()
        editor = panel.get_by_label("seats", exact=True)
        editor.fill("7")
        editor.press("Enter")
        expect(app.locator("output").last).to_have_text("7")
        expect(app.locator("output").first).to_have_text("3")
        expect(panel.locator("#state")).to_contain_text("126")
        panel.get_by_label("Components only").click()
        expect(panel.locator(".row").filter(has_text="<article")).to_have_count(0)
        panel.locator("#search").fill("Plan")
        expect(panel.locator("#matches")).to_have_text("1/2")
        panel.locator("#next").click()
        expect(panel.locator("#props")).to_contain_text("Studio")
        panel.locator("#filter").click()
        panel.locator("#pick").click()
        app.wait_for_function("window.__zidrenDevtools.snapshot().picking")
        app.locator("output").first.click()
        expect(panel.locator("#props")).to_contain_text("Starter")
        app.locator("main a").first.click()
        expect(panel.locator(".row").filter(has_text="<Card")).to_have_count(3)
        app.goto("about:blank")
        expect(panel.locator("#reason")).to_contain_text("Zidren was not detected")
        expect(panel.locator("#notice img")).to_have_js_property("naturalWidth", 128)
        expect(panel.locator("#tree")).to_be_hidden()
        expect(panel.locator("aside")).to_be_hidden()
        app.set_content('<button data-zidren-b="1">Add</button>')
        expect(panel.locator("#reason")).to_contain_text("Development inspector unavailable")
        expect(panel.locator("#notice")).to_contain_text("zidren dev")
        app.goto(f"http://127.0.0.1:{port}/pricing")
        expect(panel.locator("#notice")).to_be_hidden()
        expect(plans).to_have_count(2)
        assert not errors, errors
        browser.close()


if __name__ == "__main__":
    main()
