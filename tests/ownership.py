"""Transfer a test organization between two accounts in an isolated Accounts demo."""
import hashlib
import re
import secrets
import sqlite3
import time
from contextlib import closing

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes
from studio import Browser
from two_factor import otp


def check(app, port, browser):
    root = f"http://127.0.0.1:{port}"
    path = "/organizations"
    settings = path + "/settings"
    password = secrets.token_hex(18)
    owner, admin, other, peer = [Browser(port) for _ in range(4)]
    source = "original@example.invalid"
    target = "next@example.invalid"

    def sql(statement, *values):
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            data = db.execute(statement, values).fetchall()
            db.commit()
            return data

    def get_code(send):
        before = set(codes(app))
        send()
        token, = set(codes(app)) - before
        return token

    def verify(client):
        token = get_code(lambda: client.request("auth.request_verification", 303))
        client.request("auth.verify_email", 303, code=token)

    def enable_factor(client):
        setup = client.request("auth.begin_two_factor", 303, "/two-factor", current_password=password)
        secret = re.search(r'class="secret"[^>]*>([A-Z2-7]+)<', setup)[1]
        result = client.request("auth.confirm_two_factor", 200, "/two-factor",
                                code=otp(secret, int(time.time()) // 30))
        recovery = re.findall(r"([A-Z2-7]{4}(?:-[A-Z2-7]{4}){3})", result)
        assert len(recovery) >= 8
        return list(dict.fromkeys(recovery))

    for client, address in [(owner, source), (admin, target), (other, "other@example.invalid")]:
        client.request()
        client.request("auth.sign_up_email", 303, "/register", email=address, password=password)
    verify(owner)
    owner_codes = enable_factor(owner)
    admin_codes = enable_factor(admin)
    peer.request()
    peer.request("auth.sign_in_email", 303, email=source, password=password, code=owner_codes.pop())
    owner.request("auth.create_organization", 303, path, name="North")
    org = sql("SELECT id FROM zidren_organizations")[0][0]
    member = sql("SELECT id FROM zidren_users WHERE email=?", target)[0][0]

    def post(client, action, status=303, **fields):
        route = settings
        if action in {"invite_member", "change_member_role"}:
            route = path + "/members"
        elif action == "switch_organization":
            route = path
        return client.request("auth." + action, status, route, organization_id=org, **fields)

    def request():
        return post(owner, "request_ownership_transfer", member_id=member)

    def pending():
        return sql("SELECT id,code_hash FROM zidren_ownership_transfers")[0]

    def offer():
        code = get_code(request)
        transfer, hashed = pending()
        assert hashlib.sha256(code.encode()).hexdigest() == hashed
        assert transfer not in admin.request(path=settings)
        post(owner, "confirm_ownership_transfer", transfer_id=transfer, code=code, factor_code=owner_codes.pop())
        assert pending() == (transfer, None)
        return transfer

    post(peer, "switch_organization")
    for client, address in [(admin, target), (other, "other@example.invalid")]:
        invitation = get_code(lambda: post(owner, "invite_member", email=address))
        client.request("auth.accept_invitation", 303, path, code=invitation)
        uid = sql("SELECT id FROM zidren_users WHERE email=?", address)[0][0]
        post(owner, "change_member_role", member_id=uid, role="admin")
    post(owner, "request_ownership_transfer", 422, member_id=member)
    verify(admin)
    post(admin, "request_ownership_transfer", 403, member_id=member)
    post(owner, "request_ownership_transfer", 403, member_id=member, _csrf=other.csrf)
    code = get_code(request)
    transfer, _ = pending()
    post(owner, "rename_organization", 422, name="New name")
    assert "Finish or cancel" in owner.request(path=settings)
    post(owner, "request_ownership_transfer", 422, member_id=member)
    post(admin, "accept_ownership_transfer", 403, transfer_id=transfer)
    post(peer, "confirm_ownership_transfer", 422, transfer_id=transfer, code=code, factor_code=owner_codes[-1])
    post(owner, "confirm_ownership_transfer", 422, transfer_id=transfer, code=code)
    assert pending()[1] is not None
    post(owner, "cancel_ownership_transfer", transfer_id=transfer)
    post(owner, "confirm_ownership_transfer", 403, transfer_id=transfer, code=code)
    transfer = offer()
    assert transfer not in other.request(path=settings)
    post(owner, "rename_organization", 422, name="New name")
    post(other, "accept_ownership_transfer", 403, transfer_id=transfer)
    post(admin, "decline_ownership_transfer", transfer_id=transfer)
    post(admin, "accept_ownership_transfer", 403, transfer_id=transfer)
    transfer = offer()
    sql("UPDATE zidren_ownership_transfers SET expires=0")
    post(admin, "accept_ownership_transfer", 403, transfer_id=transfer)
    transfer = offer()
    post(owner, "change_member_role", member_id=member, role="member")
    post(owner, "change_member_role", member_id=member, role="admin")
    post(admin, "accept_ownership_transfer", 403, transfer_id=transfer)

    def window(client):
        page = browser.new_page(viewport={"width": 375, "height": 780})
        name, value = client.cookie.split("=", 1)
        page.context.add_cookies([dict(name=name, value=value, url=root)])
        page.set_default_timeout(15000)
        page.goto(root + path)
        page.evaluate("window.original = document")
        return page

    first = window(owner)
    first.get_by_role("link", name="Settings", exact=True).click()
    first.get_by_text("Choose a new owner").click()
    first.get_by_role("combobox", name="New owner").select_option(label=target)
    before = set(codes(app))
    first.get_by_role("button", name="Email me a transfer code").click()
    expect(first.get_by_label("Transfer code")).to_be_visible()
    token, = set(codes(app)) - before
    transfer, _ = pending()
    assert token not in first.content()
    first.get_by_label("Transfer code").fill(token)
    first.get_by_label("Authenticator or recovery code").fill(owner_codes.pop())
    first.get_by_role("button", name="Confirm transfer offer").click()
    expect(first.get_by_text("Waiting for the administrator", exact=False)).to_be_visible()
    post(admin, "accept_ownership_transfer", 422, transfer_id=transfer)
    second = window(admin)
    second.get_by_role("link", name="Review your ownership offer").click()
    second.get_by_label("Authenticator or recovery code").fill(admin_codes.pop())
    second.get_by_role("button", name="Accept ownership").click()
    expect(second.get_by_role("status")).to_contain_text("Ownership transferred")
    expect(second.get_by_text("Choose a new owner")).to_be_visible()
    for page in [first, second]:
        assert page.evaluate("document === window.original && document.documentElement.scrollWidth <= innerWidth")
        page.close()
    post(owner, "change_member_role", 403, member_id=member, role="member")
    post(admin, "accept_ownership_transfer", 403, transfer_id=transfer)
    assert sql("SELECT user_id FROM zidren_memberships WHERE role='owner'") == [(member,)]
    assert not sql("SELECT 1 FROM zidren_ownership_transfers")
    history = sql("SELECT action,actor_email,target FROM zidren_audit_log WHERE action LIKE 'ownership.%' ORDER BY id")
    assert history[-1] == ("ownership.transferred", target, source)
    assert all(secret not in str(history) for secret in (token, code, transfer, password))
    assert "Ownership accepted from" in admin.request(path=path + "/audit")


if __name__ == "__main__":
    run_accounts_test(check)
    print("Ownership confirmation, 2FA, expiry, cancellation, demotion and browser handoff passed.")
