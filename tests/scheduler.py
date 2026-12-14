"""Check generated schedule commands, workers, persistence and the live example."""
import os
import shutil
import sqlite3
import subprocess
import tempfile
from contextlib import closing
from pathlib import Path

from playwright.sync_api import expect, sync_playwright
from smoke import serve


def run(root, *args):
    return subprocess.check_output(args, cwd=root, text=True, timeout=1800)


def test_commands(root, app, db):
    listing = run(root, app, "schedule", "list")
    assert "every 10s" in listing and "weekday 1 at 09:00 UTC" in listing
    assert "range" not in listing and "heartbeat" in listing
    assert "Queued 0" in run(root, app, "schedule", "run")
    with closing(sqlite3.connect(db)) as conn:
        assert conn.execute("SELECT COUNT(*) FROM zidren_schedules").fetchone()[0] == 3
        conn.execute("UPDATE zidren_schedules SET next_at=unixepoch()+3600")
        conn.execute("UPDATE zidren_schedules SET next_at=unixepoch()-7200 WHERE schedule_key='weekly'")
        conn.commit()
        assert "Queued 1" in run(root, app, "schedule", "run")
        assert "Queued 0" in run(root, app, "schedule", "run")
        assert conn.execute("SELECT status FROM zidren_jobs").fetchall() == [("queued",)]
        run(root, app, "worker", "--once")
        assert conn.execute("SELECT status FROM zidren_jobs WHERE job_name='report'").fetchall() == [("completed",)]
        # A fresh worker must also enqueue due work when no external scheduler runs.
        conn.execute("UPDATE zidren_schedules SET next_at=0 WHERE schedule_key='daily'")
        conn.commit()
        run(root, app, "worker", "--once")
        assert conn.execute("SELECT dispatches FROM zidren_schedules WHERE schedule_key='daily'").fetchone()[0] == 1


def check_page(root, app, browser, standalone):
    with serve([app], root) as port:
        base = f"http://127.0.0.1:{port}"
        page = browser.new_page(viewport={"width": 360 if standalone else 1200, "height": 900})
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.goto(base)
        page.evaluate("window.originalDocument = true")
        expect(page.locator("article")).to_have_count(3)
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
        rows = page.request.get(base + "/api/schedule").json()
        assert all(set(row) == {"key", "name", "interval", "next", "count", "last", "status", "progress"} for row in rows)
        heartbeat = page.locator("[data-key=heartbeat]")
        if standalone:
            expect(page.locator("[data-key=weekly] .badge")).to_have_text("completed")
            expect(heartbeat.locator(".count")).to_have_text(str(rows[0]["count"]))
        else:
            expect(heartbeat.locator(".count")).not_to_have_text("0", timeout=25000)
            expect(heartbeat.locator(".badge")).to_have_text("completed", timeout=10000)
            expect(heartbeat.locator("progress")).to_be_visible()
        assert page.evaluate("window.originalDocument") and not errors, errors
        page.close()


def main():
    for key in list(os.environ):
        if key.startswith("ZIDREN_"):
            del os.environ[key]
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as pw:
        browser = pw.chromium.launch()
        root = Path(tmp)
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/scheduler", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"), dirs_exist_ok=True)
        for standalone in (False, True):
            db = Path(tmp) / ("release.sqlite3" if standalone else "dev.sqlite3")
            os.environ["ZIDREN_DB"] = str(db)
            name = "zidren-app.exe" if os.name == "nt" else "zidren-app"
            app = root / ("dist" if standalone else ".zidren/dev/target/debug") / name
            if standalone:
                # The demo defaults to RAM. Also test a shared queue and separate workers.
                with (root / "zidren.toml").open("a") as config:
                    config.write('\nstate = "database"\n')
                run(root, "zidren", "build")
                run(root, app, "migrate")
                test_commands(root, app, db)
            else:
                assert "daily 09:00 UTC" in run(root, "zidren", "schedule", "list")
                assert not db.exists()
            check_page(root, app, browser, standalone)
            assert db.exists() == standalone
            print("Scheduler OK:", app)
        browser.close()


if __name__ == "__main__":
    main()
