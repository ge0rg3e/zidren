"""Build the same app for RAM, SQL and optionally a disposable Redis instance."""
import os
import secrets
import shutil
import subprocess
import tempfile
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def check(driver, app, root, browser):
    memory = driver == "memory"
    persistent = driver == "database"
    db = root / "state-test.sqlite3"
    os.environ["ZIDREN_DB"] = str(db)
    if persistent:
        os.environ.pop("ZIDREN_DATABASE_URL", None)
        subprocess.run([app, "migrate"], cwd=root, check=True)
    else:
        os.environ["ZIDREN_DATABASE_URL"] = "deliberately-invalid"
        result = subprocess.run([app, "migrate"], cwd=root, capture_output=True, timeout=15)
        assert result.returncode and b"disabled" in result.stderr
        assert not db.exists()
    if memory:
        for args in [("worker", "--once"), ("schedule", "run")]:
            result = subprocess.run([app, *args], cwd=root, capture_output=True, timeout=15)
            assert result.returncode and b"process-local" in result.stderr
    else:
        subprocess.run([app, "schedule", "run"], cwd=root, check=True)
    errors = []
    with serve([app], root) as port:
        base = f"http://127.0.0.1:{port}"
        page = browser.new_page(viewport={"width": 375, "height": 820})
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(base)
        expect(page.locator("strong")).to_have_text(driver)
        expect(page.locator("h2:visible")).to_have_text("Cache is empty")
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        page.evaluate("window.originalDocument = true")
        req = page.request
        assert req.get(base + "/api/state").json()["driver"] == driver
        assert req.post(base, form={"_action": "sample", "_csrf": "invalid"}).status == 403
        token = page.locator("input[name=_csrf]").first.input_value()
        if not persistent:
            assert req.post(base, form={"_action": "sample", "_csrf": token},
                            headers={"Origin": "https://other.invalid"}).status == 403
            assert req.get(base + "/_zidren/auth/session").status == 404
        page.get_by_role("button", name="Queue sample").click()
        expect(page.get_by_text("Sample queued.")).to_be_visible()
        if not memory:
            assert req.get(base + "/api/state").json()["id"] == ""
            subprocess.run([app, "worker", "--once"], cwd=root, check=True, timeout=30)
        expect(page.locator(".sample p:visible")).to_have_text("Manual job", timeout=15000)
        sample = req.get(base + "/api/state").json()["id"]
        assert sample and page.evaluate("window.originalDocument")
        page.close()
    with serve([app], root) as port:
        base = f"http://127.0.0.1:{port}"
        page = browser.new_page()
        page.goto(base)
        expect(page.locator("h2:visible")).to_have_text("Cache is empty" if memory else f"Sample {sample}")
        page.get_by_role("button", name="Clear cache").click()
        expect(page.get_by_text("Cache cleared.")).to_be_visible()
        expect(page.locator("h2:visible")).to_have_text("Cache is empty")
        page.close()
    assert db.exists() == persistent
    assert not errors, errors
    print(driver, "OK")


def main():
    redis_url = os.environ.get("ZIDREN_REDIS_TEST_URL")
    for key in list(os.environ):
        if key.startswith("ZIDREN_"):
            del os.environ[key]
    if redis_url:
        os.environ["ZIDREN_REDIS_URL"] = redis_url
        os.environ["ZIDREN_REDIS_PREFIX"] = "test_" + secrets.token_hex(12)
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        for driver in ["memory", "database"] + (["redis"] if redis_url else []):
            root = Path(tmp) / driver
            shutil.copytree(Path(__file__).resolve().parents[1] / "examples/state", root,
                            ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"))
            config = root / "zidren.toml"
            config.write_text(config.read_text().replace('"memory"', f'"{driver}"'))
            subprocess.run(["zidren", "build"], cwd=root, check=True)
            if driver != "database":
                deps = subprocess.check_output(["cargo", "tree", "-p", "zidren-app", "--manifest-path",
                                                ".zidren/build/Cargo.toml"], cwd=root)
                assert b"sqlx" not in deps and b"sqlite" not in deps
            app = root / "dist" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
            check(driver, app, root, browser)
        browser.close()


if __name__ == "__main__":
    main()
