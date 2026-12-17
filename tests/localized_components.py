"""Exercise localized route groups, generated pictures and component recovery."""
import shutil
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def check(root, page):
    route = root / "app/routes/(shop)/[locale]"
    route.mkdir(parents=True)
    (root / "zidren.toml").write_text("name = 'demo'")
    (root / "app/images").mkdir()
    icon = Path(__file__).resolve().parents[1] / "extensions/zidren-devtools/icons/128.png"
    shutil.copy(icon, root / "app/images/Icon.png")
    (root / "app/locales").mkdir()
    for tag, title in [("en", "Hello"), ("ro", "Salut")]:
        (root / f"app/locales/{tag}.toml").write_text(f"title = '{title}'")
    (route / "page.zidren").write_text("""
<script>
  let mut tasks = ["a"]
</script>
<h1>{t("title")}</h1>
<a href="/ro">RO</a>
<Icon alt={t("title")} />
{#boundary}
  <button onclick={() => tasks.push("a")}>Duplicate key</button>
  {#each tasks as task (task)}<span>{task}</span>{/each}
{:catch}
  <aside>Recovered</aside>
{/boundary}
{#boundary}<b>Partial output</b>{data.missing}{:catch}<p>Unavailable</p>{/boundary}
""")
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    with serve(["zidren", "dev", "--port", "0"], root) as port:
        base = f"http://127.0.0.1:{port}"
        page.goto(base + "/en")
        expect(page.locator("h1")).to_have_text("Hello")
        expect(page.locator("p")).to_have_text("Unavailable")
        expect(page.locator("b")).to_have_count(0)
        assert page.locator("img").evaluate(
            'image => image.currentSrc.endsWith(".avif") && image.naturalWidth > 0'
        )
        page.get_by_role("button").click()
        expect(page.locator("aside")).to_have_text("Recovered")
        page.evaluate("window.original = document")
        page.get_by_role("link").click()
        expect(page.locator("html")).to_have_attribute("lang", "ro")
        expect(page.locator("h1")).to_have_text("Salut")
        assert page.evaluate("window.original === document")
        assert page.request.get(base + "/de").status == 404
        assert not errors, errors


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as directory, sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        check(Path(directory), browser.new_page())
        browser.close()
