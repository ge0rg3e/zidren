"""Run one Zidren browser test against its own TestApp."""
import runpy
import sys
from pathlib import Path

try:
    from playwright.sync_api import expect, sync_playwright
except ImportError:
    sys.exit("Install Playwright with python -m pip install playwright and python -m playwright install chromium")

script, url = sys.argv[1:]
sys.path.insert(0, str(Path(script).parent))
with sync_playwright() as playwright:
    browser = playwright.chromium.launch()
    try:
        page = browser.new_page(base_url=url)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        runpy.run_path(script, init_globals={"page": page, "expect": expect, "base_url": url},
                       run_name="__main__")
        if errors:
            raise RuntimeError("\n".join(errors))
    finally:
        browser.close()
