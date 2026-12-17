"""Build examples/realtime first, then run this test."""
import os
from pathlib import Path
from http.client import HTTPConnection
from playwright.sync_api import sync_playwright, expect
from smoke import serve

root = Path("examples/realtime").resolve()
exe = root / "dist" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
with serve([exe], root) as port, sync_playwright() as pw:
    browser = pw.chromium.launch()
    page = browser.new_page()
    page.goto(f"http://127.0.0.1:{port}/")
    page.wait_for_function("events.readyState === 1 && socket.readyState === 1")
    page.locator("input").fill("Live update")
    page.locator("button").click()
    expect(page.locator("output")).to_have_text("Live update")
    browser.close()
    conn = HTTPConnection("127.0.0.1", port, timeout=5)
    conn.request("GET", "/progress")
    response = conn.getresponse()
    assert response.chunked and response.read(15) == b"<!doctype html>"
    assert response.read().endswith(b"<p>Finished</p></main>")
    conn.close()
