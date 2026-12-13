"""Exercise template updates in disposable projects with the installed CLI."""
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def check_counter(browser, app):
    route = app / "app/routes/page.zidren"
    component = app / "app/components/Counter.zidren"
    source = """<script>
  let mut count = 0
</script>
<button onclick={() => count += 1}>Count {count}</button>
<style>button { color: red }</style>"""
    component.write_text(source)
    route.write_text('<main><h1>Original</h1><input name="draft" /><Counter/></main>')
    with serve(["zidren", "dev", "--port", "0"], app) as port:
        url = f"http://127.0.0.1:{port}/"
        page = browser.new_page()
        page.set_default_timeout(5000)
        errors, documents = [], []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("request", lambda r: documents.append(r.url) if r.is_navigation_request() else None)
        page.goto(url)
        page.evaluate("window.original = document")
        button = page.locator("main button")
        button.click()
        button.click()
        draft = page.locator("input")
        draft.fill("Keep this draft")
        draft.evaluate("node => node.setSelectionRange(2, 8)")
        component.write_text(source.replace("red", "blue").replace("Count ", "Total "))
        expect(button).to_have_css("color", "rgb(0, 0, 255)")
        expect(button).to_have_text("Total 2")
        expect(draft).to_be_focused()
        assert draft.evaluate("node => [node.selectionStart,node.selectionEnd]") == [2, 8]

        overlay = page.locator("[data-zidren-diagnostic]")
        component.write_text("<div>{unknown}</div>")
        expect(overlay.locator("pre")).to_contain_text("Counter.zidren")
        expect(button).to_have_text("Total 2")
        other = browser.new_page()
        assert other.goto(url).status == 500
        component.write_text(source)
        expect(overlay).to_have_count(0)
        expect(button).to_have_text("Count 2")
        expect(other.locator("main button")).to_have_text("Count 0")
        other.close()

        component.write_text("<p>{1/0}</p>")
        expect(overlay.locator("pre")).to_contain_text("Invalid arithmetic")
        component.write_text(source)
        expect(overlay).to_have_count(0)
        for i in range(5):
            route.write_text(f'<main><h1>Version {i}</h1><input name="draft" /><Counter/></main>')
        expect(page.locator("main h1")).to_have_text("Version 4")
        expect(draft).to_have_value("Keep this draft")
        button.click()
        expect(button).to_have_text("Count 3")
        assert page.evaluate("document === window.original")
        assert documents == [url], documents
        assert not errors, errors
        page.close()


def check_studio(browser, app, mode):
    name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    binary = app / name
    build = Path(os.environ.get("ZIDREN_STUDIO_BUILD", "examples/studio/.zidren/dev/target/debug"))
    shutil.copy2(build / name, binary)
    with (app / "zidren.toml").open("a") as config:
        config.write(f'\nrender = "{mode}"\n')
    route = app / "app/routes/page.zidren"
    source = route.read_text(encoding="utf-8")
    # Keep local session and task data separate even if the caller set ZIDREN_DB.
    os.environ["ZIDREN_DB"] = str(app / "test.sqlite3")
    os.environ["ZIDREN_HTTPS"] = "0"
    with serve([binary], app) as port:
        page = browser.new_page()
        page.set_default_timeout(6000)
        page.goto(f"http://127.0.0.1:{port}/")
        page.evaluate("window.original = document")
        page.get_by_text("Try the live demo").click()
        page.locator("nav button").nth(1).click()
        row = page.locator("article").filter(has_text="Sketch the welcome screen")
        row.locator("summary").click()
        editor = row.get_by_label("Task title")
        editor.fill("Unsaved design")
        row.locator("summary").click()
        draft = page.get_by_label("New task")
        draft.fill("Pending task")
        page.get_by_label("Category").select_option("Design")
        route.write_text(source.replace("<h1>Tasks", "<h1>My tasks"), encoding="utf-8")
        expect(page.locator("h1")).to_have_text("My tasks")
        expect(draft).to_have_value("Pending task")
        expect(page.get_by_label("Category")).to_have_value("Design")
        expect(page.locator("article:visible")).to_have_count(3)
        draft.press("Enter")
        expect(page.get_by_text("Pending task")).to_be_visible()
        expect(page.locator("article:visible")).to_have_count(4)
        row.locator("summary").click()
        expect(editor).to_have_value("Unsaved design")
        assert page.evaluate("document === window.original")
        page.close()


def main():
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        subprocess.run(["zidren", "new", "counter"], cwd=tmp, check=True)
        check_counter(browser, Path(tmp) / "counter")
        for mode in ("hybrid", "client"):
            subprocess.run(["zidren", "new", mode, "--template", "studio"], cwd=tmp, check=True)
            check_studio(browser, Path(tmp) / mode, mode)
        browser.close()
    print("Live updates, compilation recovery, focus, state and server actions passed.")


if __name__ == "__main__":
    main()
