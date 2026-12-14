"""Check the development runtime and the minified Playground in Chromium."""
import os
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def check_fields(page, port):
    page.goto(f"http://127.0.0.1:{port}/ui")
    expect(page.locator("section header h2")).to_have_text(
        ["Notifications", "Dismissible alert", "Field defaults", "Disclosure"])
    expect(page.locator("section footer:visible")).to_have_count(2)
    expect(page.locator("section footer > button")).to_have_count(3)
    expect(page.locator("section [slot], section slot")).to_have_count(0)
    reset = page.get_by_role("button", name="Reset alerts")
    expect(reset).to_be_disabled()
    weekly, mentions, launch = page.get_by_role("switch").all()
    expect(weekly).to_be_checked()
    expect(mentions).not_to_be_checked()
    expect(launch).not_to_be_checked()
    weekly.uncheck()
    expect(page.get_by_text("All muted", exact=True)).to_be_visible()
    page.get_by_role("button", name="Enable all").click()
    for switch in (weekly, mentions, launch):
        expect(switch).to_be_checked()
    expect(page.locator("section header output")).to_have_text("All enabled", use_inner_text=True)
    page.get_by_role("button", name="Mute all").click()
    for switch in (weekly, mentions, launch):
        expect(switch).not_to_be_checked()
    mentions.check()
    expect(page.get_by_text("Custom alerts", exact=True)).to_be_visible()
    team = page.locator('input[name="team"]')
    expect(team).to_have_attribute("placeholder", "Workspace")
    team.fill("Acme")
    expect(page.get_by_text("Hello, Acme!", exact=True)).to_be_visible()
    page.get_by_label("Field label").fill("Company")
    expect(team).to_have_attribute("placeholder", "Company")
    expect(page.get_by_label("Company")).to_have_value("Acme")
    expect(page.get_by_label("Project", exact=True)).to_have_attribute("placeholder", "Launch site")
    clear = page.get_by_role("button", name="Clear name")
    clear.click()
    expect(team).to_have_value("")
    expect(clear).to_be_disabled()
    expect(mentions).to_be_checked()
    expect(weekly).not_to_be_checked()
    reset.click()
    expect(reset).to_be_disabled()
    expect(weekly).to_be_checked()
    expect(mentions).not_to_be_checked()


def check_plans(page, port):
    page.goto(f"http://127.0.0.1:{port}/pricing")
    first, second = page.locator("article").all()
    # Record every attempted boolean attribute update in the other component.
    # A full effect sweep would touch disabled, hidden and checked here.
    second.evaluate("""card => {
        window.touches = 0;
        for (const element of card.querySelectorAll("*")) {
            const toggle = element.toggleAttribute;
            element.toggleAttribute = function(...args) {
                window.touches++;
                return toggle.apply(this, args);
            }
        }
    }""")
    first.get_by_label("Add one seat").click()
    first.get_by_role("checkbox").check()
    expect(first).to_contain_text("$320")
    first.get_by_role("button", name="Reset").click()
    expect(first.get_by_role("checkbox")).not_to_be_checked()
    expect(first.get_by_role("slider")).to_have_value("3")
    first.get_by_role("slider").press("Home")
    expect(first.get_by_label("Remove one seat")).to_be_disabled()
    expect(second.get_by_role("slider")).to_have_value("3")
    assert page.evaluate("window.touches") == 0
    second.get_by_label("Add one seat").click()
    assert page.evaluate("window.touches") > 0
    expect(second).to_contain_text("$72")


def main():
    binary = "zidren-app.exe" if os.name == "nt" else "zidren-app"
    release = Path("examples/playground/dist") / binary
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page()
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        app = Path(tmp) / "demo"
        subprocess.run(["zidren", "new", "demo"], cwd=tmp, check=True)
        rows = ",".join(map(str, range(500)))
        (app / "app/routes/page.zidren").write_text("""
<script>
  let mut enabled = false
  let mut ready = false
  let rows = [ROWS]
</script>
<button onclick={() => enabled = !enabled}>Enable</button>
<input type="checkbox" bind:checked={ready}/>
{#each rows as row}
  <p hidden={!(enabled && ready)}>{row}</p>
{/each}
""".replace("ROWS", rows))
        with serve(["zidren", "dev", "--port", "0"], app) as port:
            check_plans(page, port)
            page.add_init_script("""{
                window.lookups = 0;
                for (const method of ["querySelector", "querySelectorAll"]) {
                    const original = document[method];
                    document[method] = function(selector) {
                        if (selector.startsWith("[data-zidren-")) window.lookups++;
                        return original.call(this, selector);
                    }
                }
            }""")
            page.goto(f"http://127.0.0.1:{port}/")
            assert page.evaluate("window.lookups") == 1
            rows = page.locator("p:visible")
            expect(rows).to_have_count(0)
            page.get_by_text("Enable", exact=True).click()
            expect(rows).to_have_count(0)
            page.get_by_role("checkbox").check()
            expect(rows).to_have_count(500)
            page.get_by_text("Enable", exact=True).click()
            expect(rows).to_have_count(0)
            page.locator("p").first.evaluate("""node => {
                window.hiddenWrites = 0;
                const toggle = node.toggleAttribute;
                node.toggleAttribute = function(...args) {
                    window.hiddenWrites++;
                    return toggle.apply(this, args);
                }
            }""")
            page.get_by_role("checkbox").uncheck()
            assert page.evaluate("window.hiddenWrites") == 0
        with serve([release.resolve()], release.parent) as port:
            check_plans(page, port)
            check_fields(page, port)
        assert not errors, errors
        browser.close()
    print("Independent plans, reactive prop defaults, batched updates and one lookup for 500 rows passed.")


if __name__ == "__main__":
    main()
