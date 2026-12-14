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
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import parse_qs, urlencode, urlsplit
from urllib.request import Request, urlopen

from playwright.sync_api import expect, sync_playwright
from smoke import serve


SECRET = "whsec_local_fixture_only"
KEY = "sk_test_zidren_local"
RETURN = "http://localhost:3016/"
CHECKOUT = "https://checkout.stripe.com/c/pay/cs_demo"
PORTAL = "https://billing.stripe.com/p/session/demo"


INVOICE = "https://invoice.stripe.com/i/secret"
PDF = "https://invoice.stripe.com/i/secret/pdf"


def invoice(identifier):
    return {"id": identifier, "number": "INV-2026-01", "created": 1750000000,
            "customer": "cus_other" if identifier == "in_other" else "cus_demo",
            "customer_email": "private@example.org", "livemode": identifier == "in_live",
            "currency": "ron", "total": 12900, "amount_paid": 12900, "amount_remaining": 0,
            "status": "draft" if identifier == "in_draft" else "paid",
            "hosted_invoice_url": INVOICE, "invoice_pdf": PDF if identifier != "in_bad" else "https://other.invalid"}


def refund_record(identifier):
    return {"id": identifier, "amount": 200 if identifier == "re_partial" else 1000, "currency": "ron",
            "charge": "ch_other" if identifier == "re_other" else "ch_demo", "payment_intent": "pi_demo",
            "status": "succeeded", "metadata": {"secret": "merchant-only"}}


def dispute_record(identifier):
    return {"id": identifier, "charge": "ch_other" if identifier == "du_other" else "ch_demo",
            "payment_intent": "pi_demo", "livemode": identifier == "du_live", "amount": 1200, "currency": "ron",
            "evidence_details": {"due_by": 4102444800, "has_evidence": False,
                                 "past_due": identifier == "du_late", "submission_count": 0},
            "status": "needs_response", "reason": "general", "evidence": {"customer_name": "merchant-only"}}


def check_merchant(page, base, remote, db, csrf, send):
    def call(action, identifier, op="", status=201, token=csrf, **extra):
        result = page.request.post(base + "/api/merchant", headers={"X-Zidren-CSRF": token},
                                   data={"action": action, "id": identifier, "op": op, **extra})
        assert result.status == status, (action, identifier, result.status, result.text())
        assert not any(secret in result.text() for secret in ("ch_demo", "cus_demo", "merchant-only", KEY))
        return result.json()

    start = len(remote.calls)
    call("refund", "pi_demo", "first", 403)
    with closing(sqlite3.connect(db)) as conn:
        conn.execute("INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users WHERE id=1")
        conn.execute("INSERT INTO zidren_organizations VALUES('example','Example')")
        conn.execute("INSERT INTO zidren_stripe_organizations VALUES('example',0,'org','cus_org')")
        conn.commit()
        call("refund", "pi_demo", "first", 403, token="wrong")
        call("refund", "pi_demo", "", 422)
        call("refund", "pi_demo", "zero", 422, amount=0)
        call("refund", "pi_../other", "path", 422)
        assert len(remote.calls) == start
        call("refund", "pi_demo", "org", 403, org="example")
        call("refund", "pi_live", "mode", 403)
        call("refund", "pi_other", "other", 403)
        call("refund", "pi_wrong", "wrong", 403)
        call("refund", "pi_disputed", "disputed", 422)
        call("refund", "pi_demo", "too-much", 422, amount=1201)
        call("read", "re_other", status=403)
        call("dispute", "du_live", status=403)
        call("stage", "du_other", "no", 403)
        call("stage", "du_late", "late", 422)
        call("send", "du_demo", "no-evidence", 422)
        assert not [c for c in remote.calls[start:] if c[0] == "POST"]
        conn.execute("UPDATE zidren_stripe_operations SET created=0")
        conn.commit()
        before = len(remote.calls)
        call("refund", "pi_demo", "too-much", 422, amount=1201)
        assert len(remote.calls) == before
        remote.fail_refund = True
        call("refund", "pi_demo", "partial", 500, amount=200)
        key = remote.calls[-1][3]
        partial = call("refund", "pi_demo", "partial", amount=200)
        assert partial["amount"] == 200 and partial["id"] == "re_partial"
        assert remote.calls[-1][3] == key
        conn.execute("UPDATE zidren_stripe_operations SET created=0")
        conn.commit()
        assert call("refund", "pi_demo", "partial", amount=200) == partial
        call("refund", "pi_demo", "partial", 422, amount=300)
        call("refund", "pi_demo", "over", 422, amount=1001)
        assert call("refund", "pi_demo", "rest")["amount"] == 1000
        assert len([c for c in remote.calls if c[1] == "/v1/refunds"]) == 3
        assert call("dispute", "du_org", org="example")["status"] == "needs_response"
        assert call("stage", "du_demo", "draft")["evidence_details"]["has_evidence"]
        assert call("send", "du_demo", "submit")["status"] == "under_review"
        assert call("send", "du_demo", "submit")["status"] == "under_review"
        call("accept", "du_demo", "closed", 422)
        assert call("accept", "du_accept", "accept")["status"] == "lost"
        assert len([c for c in remote.calls if c[0] == "POST" and "/disputes/" in c[1]]) == 3
        assert send("evt_ref", kind="refund.updated", customer=None, **refund_record("re_partial")).ok
        dispute = dispute_record("du_demo")
        assert send("evt_du", kind="charge.dispute.created", customer="cus_wrong", **dispute).status == 500
        assert send("evt_du", kind="charge.dispute.created", customer=None, **dispute).ok
        assert send("evt_du", kind="charge.dispute.created", customer=None, **dispute).json()["duplicate"]
        assert conn.execute("SELECT COUNT(*) FROM billing_events").fetchone() == (2,)
        conn.execute("UPDATE zidren_users SET email='other@example.org' WHERE id=1")
        conn.execute("UPDATE zidren_verified SET email='other@example.org' WHERE user_id=1")
        conn.commit()
        call("dispute", "du_demo", status=403)
    page.goto(base)
    expect(page.get_by_text("Recent payment events")).to_be_visible()
    expect(page.get_by_text("needs response", exact=True)).to_be_visible()
    assert "merchant-only" not in page.content()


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
        item = {"id": "sub_demo", "customer": "cus_demo", "status": self.server.status,
                "trial_end": self.server.trial_end,
                "cancel_at_period_end": self.server.pending,
                "items": {"data": [{"id": "si_demo", "price": {"id": self.server.price},
                                    "quantity": 3, "current_period_end": int(time.time()) + 7200}]}}
        if path.path == "/v1/customers":
            assert fields == {"metadata[user_id]": ["1"]}
            data = {"id": "cus_demo"}
        elif path.path == "/v1/checkout/sessions":
            assert fields["customer"] == ["cus_demo"] and fields["line_items[0][quantity]"] == ["1"]
            assert fields["success_url"] == fields["cancel_url"] == [RETURN]
            data = {"id": "cs_demo", "url": CHECKOUT, "amount_total": 1500, "customer": "cus_demo",
                    "livemode": False, "currency": "ron", "mode": fields["mode"][0]}
        elif path.path.startswith("/v1/checkout/sessions/"):
            assert self.command == "GET" and fields == {"expand[]": ["line_items"]}
            sid = path.path.rsplit("/", 1)[1]
            discount = 300 if sid == "cs_demo" else 0
            data = {"id": sid, "customer": "cus_demo", "amount_total": 1500 - discount, "currency": "ron",
                    "allow_promotion_codes": True, "amount_subtotal": 1500, "total_details": {"amount_discount": discount},
                    "mode": "payment", "livemode": False, "status": "complete", "payment_status": "paid",
                    "payment_intent": sid.replace("cs_", "pi_"),
                    "line_items": {"has_more": False, "data": [{"price": {"id": self.server.pack_price},
                                  "currency": "ron", "amount_total": 1500 - discount, "quantity": 1,
                                  "amount_subtotal": 1500, "amount_discount": discount}]}}
        elif path.path == "/v1/billing_portal/sessions":
            expected = {"customer": ["cus_demo"], "return_url": [RETURN]}
            if "flow_data[type]" in fields:
                expected.update({
                    "flow_data[type]": ["subscription_update_confirm"],
                    "flow_data[subscription_update_confirm][subscription]": ["sub_demo"],
                    "flow_data[subscription_update_confirm][items][0][id]": ["si_demo"],
                    "flow_data[subscription_update_confirm][items][0][quantity]": ["3"],
                    "flow_data[subscription_update_confirm][items][0][price]": [
                        "price_basic" if self.server.price == "price_pro" else "price_pro"],
                })
            assert fields == expected
            data = {"id": "bps_demo", "url": PORTAL}
        elif path.path.startswith("/v1/payment_intents/"):
            assert fields == {"expand[]": ["latest_charge"]}
            intent = path.path.split("/")[-1]
            data = {"id": intent, "status": "succeeded", "customer": "cus_other" if intent == "pi_other" else "cus_demo",
                    "livemode": intent == "pi_live", "currency": "ron",
                    "latest_charge": {"id": "ch_demo", "payment_intent": intent, "paid": True, "livemode": False,
                                      "customer": "cus_other" if intent == "pi_wrong" else "cus_demo", "currency": "ron",
                                      "amount_captured": 1200, "amount_refunded": self.server.refunded,
                                      "disputed": intent == "pi_disputed"}}
        elif path.path == "/v1/refunds":
            assert self.command == "POST" and fields["payment_intent"] == ["pi_demo"]
            if self.server.fail_refund:
                self.server.fail_refund = False
                self.send_error(503)
                return
            if "amount" in fields:
                assert fields["amount"] == ["200"]
            data = refund_record("re_partial" if "amount" in fields else "re_rest")
            self.server.refunded += data["amount"]
        elif path.path.startswith("/v1/refunds/"):
            data = refund_record(path.path.split("/")[-1])
        elif path.path.startswith("/v1/charges/"):
            charge = path.path.split("/")[-1]
            data = {"id": charge, "payment_intent": "pi_demo", "livemode": False,
                    "customer": charge.replace("ch_", "cus_")}
        elif path.path.startswith("/v1/disputes/"):
            did = path.path.split("/")[3]
            data = self.server.disputes.setdefault(did, dispute_record(did))
            if did == "du_org":
                data["charge"] = "ch_org"
            if self.command == "POST":
                if path.path.endswith("/close"):
                    assert not fields and did == "du_accept"
                    data["status"] = "lost"
                elif fields["submit"] == ["false"]:
                    assert fields["evidence[uncategorized_text]"] == ["Proof of delivery"]
                    data["evidence_details"]["has_evidence"] = True
                else:
                    assert fields == {"submit": ["true"]} and data["evidence_details"]["has_evidence"]
                    data["status"] = "under_review"
        elif path.path == "/v1/invoices":
            assert self.command == "GET" and fields["customer"] == ["cus_demo"] and fields["limit"] == ["10"]
            cursor = fields.get("starting_after")
            if cursor:
                assert cursor == ["in_demo"]
                data = {"data": [invoice("in_older")], "has_more": False}
            else:
                data = {"data": [invoice("in_draft"), invoice(self.server.invoice_id)], "has_more": True}
        elif path.path.startswith("/v1/invoices/"):
            assert self.command == "GET"
            data = invoice(path.path.split("/")[-1])
        elif path.path == "/v1/subscriptions":
            if self.server.slow:
                time.sleep(0.35)
            if self.server.unavailable:
                self.send_error(503)
                return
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


def check_invoices(page, base, remote):
    history, api = base + "/invoices", base + "/api/invoices"
    request = page.request
    assert not any(path.startswith("/v1/invoices") for _, path, _, _ in remote.calls)
    page.goto(base)
    page.evaluate("window.original = document")
    page.get_by_role("link", name="Invoice history").click()
    expect(page.get_by_text("129.00 RON")).to_be_visible()
    assert page.evaluate("window.original === document")
    assert page.locator("article").count() == 1
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    result = request.get(api)
    assert result.status == 200 and result.json()["next"] == "in_demo"
    assert result.json()["data"][0]["can_download"]
    for secret in ["in_draft", "cus_demo", "secret", "private@example.org", KEY, SECRET]:
        assert secret not in page.content() and secret not in result.text()
    older = request.get(api + "?after=in_demo").json()
    assert older["next"] is None and older["data"][0]["id"] == "in_older"
    assert request.get(api + "?after=in_other").status == 403
    assert request.get(api + "?after=bad").status == 422
    form = {"_action": "stripe.invoice_pdf", "invoice": "in_demo"}
    for key in ["_csrf", "_attempt"]:
        form[key] = page.locator(f'[name="{key}"]').first.input_value()
    assert request.post(base, form=form, max_redirects=0).status == 403
    assert request.post(history, form={**form, "_csrf": "bad"}).status == 403
    for identifier, status in [("in_other",403), ("in_live",403), ("in_draft",403),
                               ("in_bad",422), ("in_../demo",422)]:
        result = request.post(history, form={**form, "invoice": identifier}, max_redirects=0)
        assert result.status == status and "location" not in result.headers, (identifier, result.status)
    result = request.post(history, form=form, max_redirects=0)
    assert result.status == 303 and result.headers["location"] == PDF
    assert "no-store" in result.headers["cache-control"]
    page.get_by_role("button", name="View invoice").click()
    page.wait_for_url(INVOICE)
    page.goto(history)
    page.get_by_role("button", name="Download PDF").click()
    page.wait_for_url(PDF)
    remote.invoice_id = "in_other"
    assert request.get(api).status == 403
    remote.invoice_id = "in_demo"


def check(page, base, remote, db):
    page.set_default_timeout(12000)
    page.route("https://*.stripe.com/**", lambda route: route.fulfill(body="Hosted page"))
    assert page.request.get(base + "/api/invoices").status == 403
    page.goto(base)
    page.get_by_label("Email", exact=True).first.fill("buyer@example.org")
    page.get_by_label("Password", exact=True).first.fill("a long test password")
    page.get_by_role("button", name="Create account").click()
    expect(page.get_by_text("No subscriptions yet.")).to_be_visible()
    assert not remote.calls
    request = page.request
    pro = base + "/api/pro"
    assert request.get(pro).status == 403
    assert request.get(base + "/api/invoices").json() == {"data": [], "next": None}
    csrf = page.locator('[name="_csrf"]').first.input_value()
    attempt = page.locator('[name="_attempt"]').first.input_value()
    form = {"_action": "stripe.checkout", "_csrf": csrf, "_attempt": attempt, "plan": "pack"}
    assert request.post(base, form={**form, "_csrf": "bad"}).status == 403
    assert request.post(base, form=form, headers={"Origin": "https://other.invalid"}).status == 403
    assert request.post(base, form={**form, "plan": "price_unknown"}).status == 422
    assert not remote.calls
    for _ in range(2):
        response = request.post(base, form={**form, "customer": "cus_other", "quantity": "9",
                                           "coupon": "hacked", "promotion_code": "promo_bad",
                                           "success_url": "https://other.invalid"}, max_redirects=0)
        assert response.status == 303 and response.headers["location"] == CHECKOUT
    assert len(remote.calls) == 3 and remote.calls[1][3] == remote.calls[2][3]
    assert remote.calls[1][2]["mode"] == ["payment"]
    assert remote.calls[1][2]["line_items[0][price]"] == ["price_pack"]
    assert remote.calls[1][2]["allow_promotion_codes"] == ["true"]
    assert not any(k.startswith("discounts") for k in remote.calls[1][2])
    assert request.post(base, form={**form, "plan": "offer"}, max_redirects=0).status == 303
    assert remote.calls[-1][2]["discounts[0][promotion_code]"] == ["promo_welcome"]
    assert "allow_promotion_codes" not in remote.calls[-1][2]
    page.get_by_role("button", name="Subscribe to Pro").click()
    page.wait_for_url(CHECKOUT)
    assert remote.calls[-1][2]["mode"] == ["subscription"]
    assert remote.calls[-1][2]["line_items[0][price]"] == ["price_pro"]
    assert remote.calls[-1][3] != remote.calls[1][3]
    assert "subscription_data[trial_period_days]" not in remote.calls[1][2]
    trial = remote.calls[-1]
    assert trial[2]["discounts[0][coupon]"] == ["launch-25"]
    assert "allow_promotion_codes" not in trial[2]
    assert trial[2]["subscription_data[trial_period_days]"] == ["14"]
    assert abs(int(trial[2]["expires_at"][0]) - time.time() - 3600) < 60
    retry = {**form, "plan": "pro", "_attempt": "a" * 64}
    assert request.post(base, form=retry, max_redirects=0).status == 303
    assert remote.calls[-1] == trial
    assert request.post(base, form={**retry, "plan": "basic"}, max_redirects=0).status == 422
    check_invoices(page, base, remote)
    remote.active = True
    page.goto(base)
    page.evaluate("window.original = document")
    page.get_by_role("button", name="Subscribe to Pro").click()
    expect(page.get_by_role("alert")).to_contain_text("existing subscription")
    expect(page.get_by_text("Pro workspace")).to_be_visible()
    count = len(remote.calls)
    assert request.get(pro).json() == {"used": 0, "limit": 1}
    assert len(remote.calls) == count
    create = page.get_by_role("button", name="Create project")
    create.click()
    expect(page.get_by_text("Projects created: 1")).to_be_visible()
    create.click()
    expect(page.get_by_role("alert")).to_contain_text("Project limit reached")
    assert request.get(pro).status == 422
    switch = {**form, "_action": "stripe.change_plan", "subscription": "sub_demo", "plan": "basic"}
    for invalid in ["pro", "pack", "price_other"]:
        assert request.post(base, form={**switch, "plan": invalid}, max_redirects=0).status == 422
    assert request.post(base, form={**switch, "subscription": "sub_other"}).status == 403
    for action in ["stripe.cancel", "stripe.restore"]:
        response = request.post(base, form={**form, "_action": action, "subscription": "sub_other"})
        assert response.status == 403
    page.get_by_role("button", name="Cancel at period end").click()
    keep = page.get_by_role("button", name="Keep subscription")
    expect(keep).to_be_visible()
    assert remote.pending
    assert request.post(base, form=switch, max_redirects=0).status == 422
    keep.click()
    expect(page.get_by_role("button", name="Cancel at period end")).to_be_visible()
    assert not remote.pending and page.evaluate("window.original === document")
    assert all(value not in page.content() for value in (KEY, SECRET, "cus_demo"))
    page.get_by_role("button", name="Switch to Basic").click()
    page.wait_for_url(PORTAL)
    assert remote.calls[-1][2]["flow_data[type]"] == ["subscription_update_confirm"]
    page.goto(base)
    page.get_by_role("button", name="Open billing portal").click()
    page.wait_for_url(PORTAL)
    assert sum(path == "/v1/customers" for _, path, _, _ in remote.calls) == 1

    url = base + "/webhooks/stripe"
    assert request.post(url, data={}).status == 400
    assert request.get(url).status == 405

    def send(event="evt_demo", age=0, change=False, live=False, kind="checkout.session.completed", **overrides):
        timestamp = str(int(time.time()) - age)
        raw = json.dumps({"id": event, "livemode": live, "type": kind,
                          "data": {"object": {"customer": "cus_demo", "id": "cs_demo",
                                              "payment_status": "paid", "mode": "payment",
                                              "currency": "ron", "amount_total": 1200,
                                              "payment_intent": "pi_demo", **overrides}}}, indent=2).encode()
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
        def balance():
            return conn.execute("SELECT balance FROM zidren_credit_balances WHERE customer_id='cus_demo' AND live=0").fetchone()

        assert balance() is None
        assert conn.execute("SELECT credits, amount, currency FROM zidren_credit_orders").fetchall() == [(2, 1500, "ron")]
        for override in [{"amount_total": 1}, {"currency": "usd"}, {"customer": "cus_other"}]:
            assert send(**override).status == 500
        remote.pack_price = "price_wrong"
        assert send().status == 500
        remote.pack_price = "price_pack"
        assert balance() is None
        conn.execute("CREATE TRIGGER fail BEFORE INSERT ON billing_receipts BEGIN SELECT RAISE(FAIL,'busy'); END")
        conn.commit()
        assert send().status == 500
        assert balance() == (2,)  # The app handler failed after the credit transaction committed.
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
        assert send("evt_delayed", kind="checkout.session.async_payment_succeeded").status == 200
        assert balance() == (2,)
    page.goto(base)
    expect(page.get_by_text("Confirmed checkouts: 1")).to_be_visible()
    expect(page.get_by_text("Credit balance: 2")).to_be_visible()
    operation = page.locator('[name="operation"]').input_value()
    page.evaluate("window.original = document")
    page.get_by_role("button", name="Use one credit").click()
    expect(page.get_by_text("Credit balance: 1")).to_be_visible()
    assert page.evaluate("window.original === document")
    debit = {"_action": "use_credit", "_csrf": csrf, "operation": operation}
    replay = request.post(base, form=debit)
    assert replay.ok
    with closing(sqlite3.connect(db)) as conn:
        assert balance() == (1,)
    cookies = "; ".join(c["name"] + "=" + c["value"] for c in page.context.cookies(base))

    def spend(n):
        payload = urlencode({**debit, "operation": str(n) * 64}).encode()
        try:
            with urlopen(Request(base, data=payload, headers={"Cookie": cookies, "Origin": base}), timeout=30) as result:
                return result.status
        except HTTPError as error:
            return error.code

    with ThreadPoolExecutor(max_workers=2) as pool:
        results = sorted(pool.map(spend, [1, 2]))
    assert results == [200, 422], results
    with closing(sqlite3.connect(db)) as conn:
        assert balance() == (0,)
        assert conn.execute("SELECT COUNT(*) FROM zidren_credit_debits").fetchone() == (2,)
        assert send("evt_partial", kind="charge.refunded", refunded=False).status == 200
        assert balance() == (0,)
        for event in ["evt_refund_1", "evt_refund_2"]:
            assert send(event, kind="charge.refunded", refunded=True).status == 200
            assert balance() == (-2,)
        conn.execute("""INSERT INTO zidren_credit_orders(session_id,live,customer_id,price_id,amount,currency,credits)
            VALUES('cs_other',0,'cus_demo','price_pack',1500,'ron',2)""")
        conn.commit()
        other = {"id":"cs_other", "payment_intent":"pi_other", "amount_total":1500}
        assert send("evt_pending", payment_status="unpaid", **other).status == 200
        assert send("evt_early", kind="charge.refunded", refunded=True, **other).status == 200
        assert send("evt_later", kind="checkout.session.async_payment_succeeded", **other).status == 200
        assert balance() == (-2,)
    check_merchant(page, base, remote, db, csrf, send)
    kind = "customer.subscription.updated"
    remote.price = "price_basic"
    assert send("evt_plan", kind=kind).status == 200
    count = len(remote.calls)
    assert request.get(pro).status == 403
    assert send("evt_plan", kind=kind).json()["duplicate"]
    assert len(remote.calls) == count
    assert request.post(base, form={"_action": "create_project", "_csrf": csrf}).status == 403
    page.goto(base)
    expect(page.get_by_text("Basic plan active")).to_be_visible()
    expect(page.get_by_text("Pro workspace")).to_have_count(0)
    page.get_by_role("button", name="Switch to Pro").click()
    page.wait_for_url(PORTAL)
    remote.status, remote.price = "trialing", "price_pro"
    assert send("evt_trial", kind=kind).status == 200
    assert request.get(pro).status == 422  # Active trial, quota already consumed
    remote.trial_end = int(time.time()) - 1
    assert send("evt_expired", kind=kind).status == 200
    assert request.get(pro).status == 403
    remote.status = "active"
    assert send("evt_paid", kind="invoice.paid").status == 200
    assert request.get(pro).status == 422
    remote.unavailable = True
    assert send("evt_failed", kind="invoice.payment_failed").status == 500
    assert request.get(pro).status == 500
    remote.unavailable, remote.status = False, "past_due"
    assert send("evt_failed", kind="invoice.payment_failed").status == 200
    assert send("evt_late", kind="invoice.paid").status == 200
    assert request.get(pro).status == 403
    with closing(sqlite3.connect(db)) as conn:
        assert conn.execute("SELECT COUNT(*) FROM billing_projects").fetchone() == (1,)
        conn.execute("UPDATE zidren_stripe_snapshots SET synced=unixepoch()-3601")
        conn.commit()
        remote.status = "active"
        count = len(remote.calls)
        assert request.get(pro).status == 422
        assert len(remote.calls) == count + 1
        conn.execute("UPDATE zidren_stripe_snapshots SET synced=0")
        conn.commit()
        cookies = "; ".join(c["name"] + "=" + c["value"] for c in page.context.cookies(base))

        def concurrent_check(_):
            try:
                with urlopen(Request(pro, headers={"Cookie": cookies}), timeout=15) as result:
                    return result.status
            except HTTPError as error:
                return error.code

        remote.slow = True
        count = len(remote.calls)
        with ThreadPoolExecutor(max_workers=3) as pool:
            statuses = list(pool.map(concurrent_check, range(3)))
        assert statuses == [422] * 3, statuses
        assert len(remote.calls) == count + 1
        assert conn.execute("SELECT COUNT(*) FROM zidren_stripe_trials").fetchone() == (1,)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp, ThreadingHTTPServer(("127.0.0.1", 0), Provider) as remote:
        remote.calls, remote.active, remote.pending = [], False, False
        remote.status, remote.price, remote.unavailable = "active", "price_pro", False
        remote.pack_price = "price_pack"
        remote.invoice_id = "in_demo"
        remote.slow = False
        remote.refunded, remote.fail_refund, remote.disputes = 0, False, {}
        remote.trial_end = int(time.time()) + 3600
        threading.Thread(target=remote.serve_forever, daemon=True).start()
        root = Path(tmp)
        db = root / "test.sqlite3"
        shutil.copytree(Path(__file__).resolve().parents[1] / "examples/billing", root,
                        ignore=shutil.ignore_patterns(".zidren", "dist", ".env*"), dirs_exist_ok=True)
        merchant = root / "app/routes/api/merchant"
        merchant.mkdir(exist_ok=True)
        shutil.copyfile(Path(__file__).with_name("merchant.rs"), merchant / "api.rs")
        for setting in ["ZIDREN_DATABASE_URL", "ZIDREN_AUTH_STORAGE", "ZIDREN_STRIPE_SUCCESS_URL"]:
            os.environ.pop(setting, None)
        os.environ.update(STRIPE_SECRET_KEY=KEY, STRIPE_WEBHOOK_SECRET=SECRET, ZIDREN_DB=str(db),
                          ZIDREN_STRIPE_TEST_PORT=str(remote.server_port), ZIDREN_STRIPE_RETURN_URL=RETURN,
                          ZIDREN_STRIPE_CREDITS="pack=2", ZIDREN_STRIPE_TRIALS="pro=14,basic=7", ZIDREN_PLAN_LIMITS="pro.projects=1",
                          ZIDREN_STRIPE_OPERATORS="1:buyer@example.org",
                          ZIDREN_STRIPE_DISCOUNTS="pro=coupon:launch-25,pack=codes,offer=promotion:promo_welcome",
                          ZIDREN_STRIPE_PLANS="pro:subscription:price_pro,pack:payment:price_pack,basic:subscription:price_basic,offer:payment:price_sale")
        subprocess.run(["zidren", "db", "migrate"], cwd=root, check=True)
        binary = root / ".zidren/dev/target/debug" / ("zidren-app.exe" if os.name == "nt" else "zidren-app")
        with serve([binary], root) as port, sync_playwright() as pw:
            browser = pw.chromium.launch()
            check(browser.new_page(), f"http://127.0.0.1:{port}", remote, db)
            browser.close()
        remote.shutdown()
    print("Billing, discounts, credits, refunds, disputes, ownership and webhook retries passed.")
