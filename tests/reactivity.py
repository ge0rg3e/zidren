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


def check_lists(page, port):
    page.goto(f"http://127.0.0.1:{port}/list")
    page.evaluate("window.original = document")
    rows = page.locator("section label")
    expect(rows).to_have_text(["Design", "Engineering"])
    rows.first.locator("input").check()
    rows.first.evaluate("node => window.firstRow = node")
    field = page.get_by_label("Task", exact=True)
    field.fill("Design")
    expect(page.get_by_text("Add task", exact=True)).to_be_disabled()
    field.fill("<b>Ship</b>")
    field.press("Enter")
    expect(rows).to_have_text(["Design", "Engineering", "<b>Ship</b>"])
    expect(page.locator("section b")).to_have_count(0)
    page.get_by_text("Reverse", exact=True).click()
    expect(rows).to_have_text(["<b>Ship</b>", "Engineering", "Design"])
    expect(rows.last.locator("input")).to_be_checked()
    assert rows.last.evaluate("node => node === window.firstRow")
    page.get_by_text("Remove", exact=True).first.click()
    expect(rows).to_have_text(["Engineering", "Design"])
    page.get_by_text("Clear", exact=True).click()
    expect(page.get_by_text("Your checklist is empty", exact=False)).to_be_visible()
    field.fill("Restart")
    field.press("Enter")
    expect(rows).to_have_text(["Restart"])
    assert page.evaluate("window.original === document")


def check_preferences(page, port):
    page.goto(f"http://127.0.0.1:{port}/preferences")
    page.evaluate("window.original = document")
    preview = page.get_by_label("Email preview")
    note = page.get_by_label("Opening note")
    original = note.input_value()
    details = page.locator("details")
    hour = page.get_by_label("Send at")
    audience = page.get_by_label("Audience")

    def defaults():
        expect(page.get_by_role("radio", name="Weekly")).to_be_checked()
        expect(preview.locator("h2")).to_have_text("Weekly digest")
        lines = preview.locator(".line:visible")
        expect(lines).to_have_count(2)
        expect(lines).to_contain_text(["Product updates", "Engineering"])
        expect(note).to_have_value(original)
        expect(preview.locator(".intro")).to_have_text(original)
        expect(details).to_have_js_property("open", False)
        expect(hour).to_have_value("09:00")
        expect(audience).to_have_values(["Team"])

    defaults()
    page.get_by_role("radio", name="Daily").check()
    expect(preview.locator("h2")).to_have_text("Daily digest")
    page.get_by_label("Design notes").check()
    expect(preview.locator(".line:visible")).to_have_count(3)
    page.get_by_role("button", name="Clear all").click()
    expect(preview).to_contain_text("Pick at least one section")
    expect(preview.locator(".line:visible")).to_have_count(0)
    page.get_by_role("button", name="Select all").click()
    expect(page.get_by_role("checkbox", checked=True)).to_have_count(3)
    draft = "News 🎉\n<b>hello</b>"
    note.fill(draft)
    expect(preview.locator(".intro")).to_have_text(draft)
    expect(preview.locator(".intro b")).to_have_count(0)
    expect(page.locator("form small")).to_have_text(f"{len(draft)} / 140")
    for modifier in ["Control", "Meta"]:
        note.press(f"{modifier}+Enter")
        expect(details).to_have_js_property("open", True)
        expect(note).to_have_value(draft)
        note.press("Escape")
        expect(details).to_have_js_property("open", False)
    page.locator("summary").click()
    preview.get_by_role("button", name="Close settings").click()
    expect(details).to_have_js_property("open", False)
    preview.get_by_role("button", name="Edit delivery settings").click()
    hour.select_option("17:00")
    audience.select_option(["Leads", "Partners"])
    expect(preview.locator(".delivery")).to_contain_text("17:00")
    expect(preview.locator(".delivery")).to_contain_text("Leads · Partners")
    viewport = page.viewport_size
    page.set_viewport_size({"width": 360, "height": 700})
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_role("button", name="Reset to defaults").click()
    defaults()
    assert page.evaluate("window.original === document")
    page.set_viewport_size(viewport)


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
        with serve(["zidren", "dev", "--port", "0"], release.parent.parent) as port:
            check_lists(page, port)
            check_preferences(page, port)
        with serve([release.resolve()], release.parent) as port:
            check_plans(page, port)
            check_fields(page, port)
            check_lists(page, port)
            check_preferences(page, port)
        assert not errors, errors
        browser.close()
    print("Independent plans, reactive prop defaults, digest forms and batched updates passed.")


if __name__ == "__main__":
    main()
