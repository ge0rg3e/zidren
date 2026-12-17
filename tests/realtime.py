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
    base = f"http://127.0.0.1:{port}"
    context = browser.new_context()
    errors = []
    context.add_init_script("""
        window.clients = [];
        for (const key of ["WebSocket", "EventSource"]) {
          window[key] = class extends window[key] {
            constructor(...args) { super(...args); clients.push(this); }
          };
        }
    """)
    page, other = context.new_page(), context.new_page()
    for tab in (page, other):
        tab.on("pageerror", lambda error: errors.append(str(error)))
        tab.goto(base)
        expect(tab.locator("button")).to_be_enabled(timeout=10000)
    assert page.request.get(base+"/socket", headers={"Origin":"https://other.invalid"}).status == 403
    for message in ["Live update", "<strong>More & more</strong>"]:
        page.locator("input").fill(message)
        page.locator("button").click()
        expect(page.locator("input")).to_have_value("")
        for tab in (page, other):
            expect(tab.locator("output")).to_have_text([message, message])
        if message == "Live update":
            page.evaluate("clients.find(c => c instanceof WebSocket).close()")
            page.wait_for_function("clients.length === 3 && clients[2].readyState === 1")
            expect(page.locator("button")).to_be_enabled()
    page.evaluate("clients[2].send('x'.repeat(201))")
    page.evaluate("clients[2].send('  trimmed  ')")
    expect(other.locator("output")).to_have_text(["trimmed", "trimmed"])
    page.evaluate("window.dispatchEvent(new PageTransitionEvent('pagehide'))")
    page.wait_for_function("clients.every(c => c.readyState === c.CLOSED)")
    assert not errors, errors
    browser.close()
    conn = HTTPConnection("127.0.0.1", port, timeout=5)
    conn.request("GET", "/progress")
    response = conn.getresponse()
    assert response.chunked and response.read(15) == b"<!doctype html>"
    assert response.read().endswith(b"<p>Finished</p></main>")
    conn.close()
