"""Run with the new CLI on PATH. Pass a reusable scratch directory for local runs."""
import sys
import tempfile
from pathlib import Path
from urllib.request import urlopen
from playwright.sync_api import sync_playwright, expect
from smoke import serve


def run(root):
    api = root / "app/routes/api/value/api.rs"
    api.parent.mkdir(parents=True, exist_ok=True)
    (root / "zidren.toml").write_text('name="test"\n')
    (root / "app/routes/page.zidren").write_text("""<script>
  let mut count = 0
</script>
<button id="counter" onclick={() => count += 1}>{count}</button>""")
    source = """use zidren_actions::{Data, HttpContext, Result, json};
pub fn get(_: &HttpContext) -> Result<Data> { Ok(json!(123)) }
"""
    api.write_text(source)
    with serve(["zidren", "dev", "--port", "0"], root) as port, sync_playwright() as pw:
        url = f"http://127.0.0.1:{port}"
        browser = pw.chromium.launch()
        page = browser.new_page()
        page.goto(url)
        counter = page.locator("#counter")
        counter.click()
        expect(counter).to_have_text("1")
        page.get_by_role("button", name="Open DevTools").click()
        expect(page.locator("[data-zidren-devtools] section")).to_contain_text("Route")
        expect(page.locator("[data-zidren-devtools] section")).to_contain_text("State")
        api.write_text(source.replace("123", "undefined_name"))
        overlay = page.locator("[data-zidren-diagnostic]")
        expect(overlay).to_contain_text("undefined_name", timeout=90000)
        assert urlopen(url + "/api/value").read() == b"123"
        api.write_text(source.replace("123", "456"))
        expect(overlay).to_have_count(0, timeout=90000)
        assert urlopen(url + "/api/value").read() == b"456"
        expect(counter).to_have_text("1")
        browser.close()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        run(Path(sys.argv[1] if len(sys.argv) > 1 else tmp).resolve())
