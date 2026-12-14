"""Exercise the generated jobs demo, dev worker and standalone worker in Chromium."""
import os
import shutil
import sqlite3
import subprocess
import tempfile
from contextlib import closing
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def register(page, base, user):
    page.set_default_timeout(15000)
    page.goto(base)
    page.locator("section input[type=email]").first.fill(user + "@example.org")
    page.locator("section input[type=password]").first.fill("test jobs password")
    page.get_by_text("Create account").click()
    expect(page.locator("h1")).to_have_text("Text analyzer", timeout=15000)
    expect(page.get_by_text("No jobs yet.", exact=False)).to_be_visible()
    page.evaluate("window.originalDocument = true")


def submit(page, text, delay="now", retry=False):
    page.locator("textarea").fill(text)
    page.locator("select").select_option(delay)
    page.locator("input[type=checkbox]").set_checked(retry)
    with page.expect_response(lambda r: r.request.method == "POST") as response:
        page.get_by_role("button", name="Queue analysis").click()
    assert response.value.status == 200, response.value.text()[:300]
    expect(page.locator(".compose")).not_to_have_attribute("aria-busy", "true")
    assert page.evaluate("window.originalDocument")


def check(browser, base, db, root, binary, standalone):
    page = browser.new_page(viewport={"width": 375, "height": 740})
    other = browser.new_page()
    errors, requests = [], []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: requests.append(r.url) if r.url.endswith("/api/jobs") else None)
    register(page, base, "owner")
    if standalone:
        # Simulate a hidden tab, then hold a GET across two polling intervals.
        page.evaluate("Object.defineProperty(document, 'hidden', { value: true, configurable: true })")
        count = len(requests)
        page.wait_for_timeout(2200)
        assert count == len(requests)
        held = []
        page.route("**/api/jobs", lambda route: held.append(route))
        with page.expect_request("**/api/jobs", timeout=3000):
            page.evaluate("delete document.hidden; document.dispatchEvent(new Event('visibilitychange'))")
        page.wait_for_timeout(2200)
        assert len(held) == 1 and len(requests) == count + 1
        expect(page.get_by_text("No jobs yet.", exact=False)).to_be_visible()
        held[0].continue_()
        page.unroute("**/api/jobs")
    register(other, base, "other")
    submit(page, "private report", "later")
    expect(page.locator("article .status")).to_have_text("queued")
    row = page.request.get(base + "/api/jobs").json()[0]
    assert "private report" not in str(row) and "payload" not in row
    assert other.request.get(base + "/api/jobs").json() == []
    token = other.locator(".compose input[name=_csrf]").input_value()
    for action in ["cancel", "retry"]:
        response = other.request.post(base, form={"_action": action, "id": row["id"], "_csrf": token})
        assert response.status == 404, response.status
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_role("button", name="Cancel").click()
    expect(page.locator("article .status")).to_have_text("cancelled")
    if standalone:
        submit(page, "one two three")
        expect(page.locator('[data-state=queued]')).to_have_count(1)
        # Production web servers leave queued work to a separate process.
        page.wait_for_timeout(2000)
        expect(page.locator('[data-state=queued]')).to_have_count(1)
        subprocess.run([binary, "worker", "--once"], cwd=root, check=True, timeout=30)
        expect(page.locator("output").filter(has_text="3 words / 13 characters")).to_have_count(1)
        # A terminal failure must allow a manual retry without exposing the payload.
        submit(page, "test retry", "later", True)
        with closing(sqlite3.connect(db)) as conn:
            conn.execute("UPDATE zidren_jobs SET max_attempts=1,run_at=0 WHERE status='queued'")
            conn.commit()
        subprocess.run([binary, "worker", "--once"], cwd=root, check=True, timeout=30)
        expect(page.locator('[data-state=failed]')).to_have_count(1)
        page.get_by_role("button", name="Retry").click()
        expect(page.locator('[data-state=queued]')).to_have_count(1)
        page.get_by_role("button", name="Cancel").click()
        expect(page.locator('[data-state=cancelled]')).to_have_count(2)
    else:
        submit(page, "one two three", retry=True)
        page.locator("textarea").fill("next draft")
        expect(page.locator("[data-state=running]")).to_have_count(1, timeout=12000)
        completed = page.locator("article").filter(has_text="completed")
        expect(completed.locator("output")).to_have_text("3 words / 13 characters", timeout=20000)
        expect(completed.locator("small")).to_have_text("Attempts: 2")
        expect(page.locator("textarea")).to_have_value("next draft")
        with closing(sqlite3.connect(db)) as conn:
            assert conn.execute("SELECT COUNT(*) FROM zidren_jobs WHERE payload <> 'null'").fetchone()[0] == 0
    assert page.evaluate("window.originalDocument")
    assert other.request.get(base + "/api/jobs").json() == []
    page.get_by_text("Sign out", exact=True).click()
    expect(page.locator("h1")).to_have_text("Background jobs")
    count = len(requests)
    page.wait_for_timeout(1500)
    assert count == len(requests), "Polling continued after leaving the signed-in page"
    assert page.request.get(base + "/api/jobs").status == 403
    assert not errors, errors
    page.close()
    other.close()


def main():
    for key in list(os.environ):
        if key.startswith("ZIDREN_"):
            del os.environ[key]
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        root = Path(tmp)
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/jobs", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"), dirs_exist_ok=True)
        name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
        for standalone in (False, True):
            db = Path(tmp) / ("release.sqlite3" if standalone else "dev.sqlite3")
            os.environ["ZIDREN_DB"] = str(db)
            binary = root / ("dist" if standalone else ".zidren/dev/target/debug") / name
            command = ["zidren", "build"] if standalone else ["zidren", "db", "migrate"]
            subprocess.run(command, cwd=root, check=True)
            if standalone:
                subprocess.run([binary, "migrate"], cwd=root, check=True)
            with serve([binary], root) as port:
                check(browser, f"http://127.0.0.1:{port}", db, root, binary, standalone)
            print("Jobs, privacy, retries, cancellation and polling OK:", binary)
        browser.close()


if __name__ == "__main__":
    main()
