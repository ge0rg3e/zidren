"""Run the generated billing demo against a disposable Stripe protocol fixture."""
import hashlib
import hmac
import json
import os
import shutil
import sqlite3
import subprocess
import tempfile
import threading
import time
from contextlib import closing
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import parse_qs, urlsplit

from playwright.sync_api import expect, sync_playwright
from smoke import serve


SECRET = "whsec_local_fixture_only"
KEY = "sk_test_zidren_local"
RETURN = "http://localhost:3016/"
CHECKOUT = "https://checkout.stripe.com/c/pay/cs_demo"
PORTAL = "https://billing.stripe.com/p/session/demo"


class Provider(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_GET(self):
        path = urlsplit(self.path)
        body = self.rfile.read(int(self.headers.get("content-length", 0)))
        fields = parse_qs(body.decode() or path.query)
        key = self.headers.get("Idempotency-Key")
        assert self.headers["Authorization"] == "Bearer " + KEY
        assert (self.command == "POST") == bool(key)
        assert not self.headers.get("cookie") and not self.headers.get("X-Zidren-CSRF")
        self.server.calls.append((self.command, path.path, fields, key))
        item = {"id": "sub_demo", "customer": "cus_demo", "status": "active",
                "cancel_at_period_end": self.server.pending,
                "items": {"data": [{"price": {"id": "price_pro"}, "quantity": 1}]}}
        if path.path == "/v1/customers":
            assert fields == {"metadata[user_id]": ["1"]}
            data = {"id": "cus_demo"}
        elif path.path == "/v1/checkout/sessions":
            assert fields["customer"] == ["cus_demo"] and fields["line_items[0][quantity]"] == ["1"]
            assert fields["success_url"] == fields["cancel_url"] == [RETURN]
            data = {"id": "cs_demo", "url": CHECKOUT}
        elif path.path == "/v1/billing_portal/sessions":
            assert fields == {"customer": ["cus_demo"], "return_url": [RETURN]}
            data = {"id": "bps_demo", "url": PORTAL}
        elif path.path == "/v1/subscriptions":
            assert not body and fields["customer"] == ["cus_demo"]
            data = {"data": [item] if self.server.active else [], "has_more": False}
        elif path.path == "/v1/subscriptions/sub_demo":
            if self.command == "POST":
                self.server.pending = fields["cancel_at_period_end"] == ["true"]
                item["cancel_at_period_end"] = self.server.pending
            data = item
        elif path.path == "/v1/subscriptions/sub_other":
            assert self.command == "GET"
            data = {**item, "customer": "cus_other", "id": "sub_other"}
        else:
            raise AssertionError(path)
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(data).encode())

    do_POST = do_GET


def check(page, base, remote, db):
    page.set_default_timeout(12000)
    page.route("https://*.stripe.com/**", lambda route: route.fulfill(body="Hosted page"))
    page.goto(base)
    page.get_by_label("Email", exact=True).first.fill("buyer@example.org")
    page.get_by_label("Password", exact=True).first.fill("a long test password")
    page.get_by_role("button", name="Create account").click()
    expect(page.get_by_text("No subscriptions yet.")).to_be_visible()
    assert not remote.calls
    request = page.request
    csrf = page.locator('[name="_csrf"]').first.input_value()
    attempt = page.locator('[name="_attempt"]').first.input_value()
    form = {"_action": "stripe.checkout", "_csrf": csrf, "_attempt": attempt, "plan": "pack"}
    assert request.post(base, form={**form, "_csrf": "bad"}).status == 403
    assert request.post(base, form=form, headers={"Origin": "https://other.invalid"}).status == 403
    assert request.post(base, form={**form, "plan": "price_unknown"}).status == 422
    assert not remote.calls
    for _ in range(2):
        response = request.post(base, form={**form, "customer": "cus_other", "quantity": "9",
                                           "success_url": "https://other.invalid"}, max_redirects=0)
        assert response.status == 303 and response.headers["location"] == CHECKOUT
    assert len(remote.calls) == 3 and remote.calls[1][3] == remote.calls[2][3]
    assert remote.calls[1][2]["mode"] == ["payment"]
    assert remote.calls[1][2]["line_items[0][price]"] == ["price_pack"]
    page.get_by_role("button", name="Subscribe to Pro").click()
    page.wait_for_url(CHECKOUT)
    assert remote.calls[-1][2]["mode"] == ["subscription"]
    assert remote.calls[-1][2]["line_items[0][price]"] == ["price_pro"]
    assert remote.calls[-1][3] != remote.calls[1][3]
    remote.active = True
    page.goto(base)
    page.evaluate("window.original = document")
    page.get_by_role("button", name="Subscribe to Pro").click()
    expect(page.get_by_role("alert")).to_contain_text("existing subscription")
    for action in ["stripe.cancel", "stripe.restore"]:
        response = request.post(base, form={**form, "_action": action, "subscription": "sub_other"})
        assert response.status == 403
    page.get_by_role("button", name="Cancel at period end").click()
    keep = page.get_by_role("button", name="Keep subscription")
    expect(keep).to_be_visible()
    assert remote.pending
    keep.click()
    expect(page.get_by_role("button", name="Cancel at period end")).to_be_visible()
    assert not remote.pending and page.evaluate("window.original === document")
    assert all(value not in page.content() for value in (KEY, SECRET, "cus_demo"))
    page.get_by_role("button", name="Open billing portal").click()
    page.wait_for_url(PORTAL)
    assert sum(path == "/v1/customers" for _, path, _, _ in remote.calls) == 1

    url = base + "/webhooks/stripe"
    assert request.post(url, data={}).status == 400
    assert request.get(url).status == 405

    def send(event="evt_demo", age=0, change=False, live=False):
        timestamp = str(int(time.time()) - age)
        raw = json.dumps({"id": event, "livemode": live, "type": "checkout.session.completed",
                          "data": {"object": {"customer": "cus_demo", "id": "cs_demo",
                                              "payment_status": "paid"}}}, indent=2).encode()
        digest = hmac.new(SECRET.encode(), timestamp.encode() + b"." + raw, hashlib.sha256).hexdigest()
        response = request.post(url, data=raw + (b" " if change else b""), headers={
            "Content-Type": "application/json", "Stripe-Signature": f"t={timestamp},v1=00,v1={digest}"})
        assert "set-cookie" not in response.headers
        return response

    assert send(change=True).status == 400
    assert send(age=330).status == send(age=-330).status == 400
    assert send(live=True).status == 403
    with closing(sqlite3.connect(db)) as conn:
        assert conn.execute("SELECT COUNT(*) FROM zidren_stripe_events").fetchone() == (0,)
        conn.execute("CREATE TRIGGER fail BEFORE INSERT ON billing_receipts BEGIN SELECT RAISE(FAIL,'busy'); END")
        conn.commit()
        assert send().status == 500
        conn.execute("DROP TRIGGER fail")
        conn.commit()
        assert send().json() == {"received": True}
        assert send().json()["duplicate"]
        assert send("evt_second").status == 200
        assert conn.execute("SELECT * FROM billing_receipts").fetchall() == [("cs_demo", 1)]
        assert conn.execute("SELECT count(*) FROM zidren_stripe_events WHERE completed=1").fetchone() == (2,)
        conn.execute("INSERT INTO zidren_stripe_events VALUES('evt_busy','other',unixepoch(),0)")
        conn.commit()
        assert send("evt_busy").status == 500
        conn.execute("UPDATE zidren_stripe_events SET started=0 WHERE event_id='evt_busy'")
        conn.commit()
        assert send("evt_busy").status == 200
    page.goto(base)
    expect(page.get_by_text("Confirmed checkouts: 1")).to_be_visible()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, ThreadingHTTPServer(("127.0.0.1", 0), Provider) as remote:
        remote.calls, remote.active, remote.pending = [], False, False
        threading.Thread(target=remote.serve_forever, daemon=True).start()
        root = Path(tmp)
        db = root / "test.sqlite3"
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/billing", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"), dirs_exist_ok=True)
        for setting in ["ZIDREN_DATABASE_URL", "ZIDREN_AUTH_STORAGE", "ZIDREN_STRIPE_SUCCESS_URL"]:
            os.environ.pop(setting, None)
        os.environ.update(STRIPE_SECRET_KEY=KEY, STRIPE_WEBHOOK_SECRET=SECRET, ZIDREN_DB=str(db),
                          ZIDREN_STRIPE_TEST_PORT=str(remote.server_port), ZIDREN_STRIPE_RETURN_URL=RETURN,
                          ZIDREN_STRIPE_PLANS="pro:subscription:price_pro,pack:payment:price_pack")
        subprocess.run(["zidren", "db", "migrate"], cwd=root, check=True)
        binary = root / ".zidren/dev/target/debug" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
        with serve([binary], root) as port, sync_playwright() as pw:
            browser = pw.chromium.launch()
            check(browser.new_page(), f"http://127.0.0.1:{port}", remote, db)
            browser.close()
        remote.shutdown()
    print("Billing forms, ownership, idempotency, webhook verification and retry passed.")
