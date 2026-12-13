"""Verify the personal invitation inbox against an isolated Accounts database."""
import hashlib
import secrets
import sqlite3
import sys
from contextlib import closing

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes
from studio import Browser

ORG = "/organizations"
INBOX = "/invitations"
ACCEPT = "auth.accept_pending_invitation"
DECLINE = "auth.decline_invitation"


def check(app, port, browser):
    root = f"http://127.0.0.1:{port}"
    owner, recipient, other, visitor = [Browser(port) for _ in range(4)]
    sender = "owner@example.invalid"
    address = "recipient@example.invalid"

    def sql(statement, *values):
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            data = db.execute(statement, values).fetchall()
            db.commit()
            return data

    def mailed(send):
        before = set(codes(app))
        send()
        token, = set(codes(app)) - before
        return token

    def verify(client, email):
        if release:
            # Standalone tests run without an SMTP service.
            sql("INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users WHERE email=?", email)
        else:
            token = mailed(lambda: client.request("auth.request_verification", 303))
            client.request("auth.verify_email", 303, code=token)

    def invite(org, team=None):
        if release:
            token = secrets.token_hex(16)
            sql("""INSERT OR REPLACE INTO zidren_invitations(id,organization_id,sender,email,code_hash,expires,team_id)
                   SELECT ?,?,id,?,?,unixepoch()+900,? FROM zidren_users WHERE email=?""",
                secrets.token_hex(16), org, address, hashlib.sha256(token.encode()).hexdigest(), team, sender)
        else:
            token = mailed(lambda: owner.request("auth.invite_member", 303, ORG + "/members",
                                                 organization_id=org, email=address, team_id=team or ""))
        invitation, = sql("SELECT id FROM zidren_invitations WHERE organization_id=?", org)[0]
        return invitation, token

    for client, email in [(owner, sender), (recipient, address), (other, "other@example.invalid")]:
        client.request()
        client.request("auth.sign_up_email", 303, "/register", email=email, password=secrets.token_hex(16))
    verify(owner, sender)
    verify(other, "other@example.invalid")
    owner.request("auth.create_organization", 303, ORG, name="North Studio")
    north = sql("SELECT id FROM zidren_organizations")[0][0]
    owner.request("auth.create_team", 303, ORG + "/teams", organization_id=north, name="Product")
    team = sql("SELECT id FROM zidren_teams")[0][0]
    invitation, token = invite(north, team)
    for client in (visitor, recipient, other):
        html = client.request(path=INBOX)
        assert invitation not in html and "North Studio" not in html and sender not in html and "Product" not in html
        for action in (ACCEPT, DECLINE):
            client.request(action, 403 if client is visitor else 422, INBOX,
                           invitation_id=invitation, email=address, code=token)
    verify(recipient, address)
    assert invitation in recipient.request(path=INBOX)
    recipient.request(ACCEPT, 403, ORG, invitation_id=invitation)
    recipient.request(DECLINE, 403, INBOX, invitation_id=invitation, _csrf=other.csrf)
    stale = invitation
    invitation, token = invite(north)
    assert "Product" not in recipient.request(path=INBOX)
    recipient.request(ACCEPT, 422, INBOX, invitation_id=stale)
    owner.request("auth.revoke_invitation", 303, ORG + "/members", organization_id=north, invitation_id=invitation)
    recipient.request(ACCEPT, 422, INBOX, invitation_id=invitation)
    expired, _ = invite(north)
    sql("UPDATE zidren_invitations SET expires=0 WHERE id=?", expired)
    assert expired not in recipient.request(path=INBOX)
    recipient.request(DECLINE, 422, INBOX, invitation_id=expired)
    if release:
        invitation, token = invite(north, team)
        assert "Resend invitation" not in owner.request(path=ORG + "/members")
    else:
        manager = browser.new_page(viewport={"width": 375, "height": 780})
        name, value = owner.cookie.split("=", 1)
        manager.context.add_cookies([dict(name=name, value=value, url=root)])
        manager.goto(root + ORG + "/members")
        manager.evaluate("window.original = document")
        manager.get_by_label("Member email").fill(address)
        manager.get_by_role("combobox", name="Team").select_option(label="Product")
        before = set(codes(app))
        manager.get_by_role("button", name="Invite member").click()
        expect(manager.locator(".invite")).to_contain_text("Product")
        search = manager.get_by_role("searchbox", name="Search members and invitations")
        search.fill("owner@")
        expect(manager.locator(".invite")).to_be_hidden()
        expect(manager.get_by_text("No invitations match your search.")).to_be_visible()
        search.fill(" RECIPIENT ")
        expect(manager.locator(".invite")).to_be_visible()
        expect(manager.locator(".member")).to_be_hidden()
        assert manager.evaluate("window.original === document && document.documentElement.scrollWidth <= innerWidth")
        old_code, = set(codes(app)) - before
        old_id = sql("SELECT id FROM zidren_invitations WHERE organization_id=?", north)[0][0]
        before = set(codes(app))
        manager.get_by_role("button", name="Resend invitation").click()
        expect(manager.get_by_role("status")).to_contain_text("Invitation resent")
        expect(search).to_have_value(" RECIPIENT ")
        expect(manager.locator(".member")).to_be_hidden()
        expect(manager.locator(".invite")).to_have_count(1)
        token, = set(codes(app)) - before
        (invitation, email, team_id), = sql(
            "SELECT id,email,team_id FROM zidren_invitations WHERE organization_id=?", north)
        assert invitation != old_id and (email, team_id) == (address, team)
        expect(manager.locator(".invite form").first.locator('[name="invitation_id"]')).to_have_value(invitation)
        assert manager.evaluate("window.original === document && document.documentElement.scrollWidth <= innerWidth")
        assert "Invitation resent" in owner.request(path=ORG + "/audit")
        recipient.request(ACCEPT, 422, INBOX, invitation_id=old_id)
        recipient.request("auth.accept_invitation", 422, ORG, code=old_code)
        manager.close()
    owner.request("auth.create_organization", 303, ORG, name="South Studio")
    south = sql("SELECT id FROM zidren_organizations WHERE name='South Studio'")[0][0]
    if not release:
        other.request("auth.create_organization", 303, ORG, name="Other Studio")
        other_org = sql("SELECT id FROM zidren_organizations WHERE name='Other Studio'")[0][0]
        other.request("auth.resend_invitation", 422, ORG + "/members",
                      organization_id=other_org, invitation_id=invitation)
        owner.request("auth.invite_member", 403, ORG + "/members", organization_id=south, email=address, team_id=team)
    owner.request("auth.create_team", 303, ORG + "/teams", organization_id=south, name="Temporary")
    deleted = sql("SELECT id FROM zidren_teams WHERE organization_id=?", south)[0][0]
    revoked, old_code = invite(south, deleted)
    owner.request("auth.delete_team", 303, ORG + "/teams", organization_id=south, team_id=deleted)
    recipient.request(ACCEPT, 422, INBOX, invitation_id=revoked)
    recipient.request("auth.accept_invitation", 422, ORG, code=old_code)
    declined, second_code = invite(south)
    if not release:
        # The eight previous sends and resends share one limit across organizations.
        limited = owner.request("auth.resend_invitation", 422, ORG + "/members",
                                organization_id=south, invitation_id=declined)
        assert "Too many attempts" in limited
    recipient.request("auth.create_organization", 303, ORG, name="Personal")

    page = browser.new_page(viewport={"width": 320, "height": 760})
    page.set_default_timeout(10000)
    name, value = recipient.cookie.split("=", 1)
    page.context.add_cookies([dict(name=name, value=value, url=root)])
    page.goto(root)
    page.evaluate("window.original = document")
    page.get_by_role("link", name="Invitation inbox").click()
    cards = page.locator(".inbox article")
    expect(cards).to_have_count(2)
    expect(cards.filter(has_text="North Studio")).to_contain_text("Product")
    expect(cards.filter(has_text="South Studio")).not_to_contain_text("Product")
    expect(cards.first).to_contain_text(sender)
    for code in (token, second_code):
        assert code not in page.content() and hashlib.sha256(code.encode()).hexdigest() not in page.content()
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    south_card = cards.filter(has_text="South Studio")
    south_card.get_by_text("Decline", exact=True).click()
    south_card.get_by_role("button", name="Confirm decline").click()
    expect(cards).to_have_count(1)
    expect(page.get_by_role("status")).to_contain_text("Invitation declined")
    expect(page.get_by_role("link", name="Open Personal")).to_be_visible()
    recipient.request(ACCEPT, 422, INBOX, invitation_id=declined)
    recipient.request("auth.accept_invitation", 422, ORG, code=second_code)
    assert "Invitation declined" in owner.request(path=ORG + "/audit")
    page.set_viewport_size({"width": 1100, "height": 800})
    cards.get_by_role("button", name="Accept invitation").click()
    expect(page.get_by_role("status")).to_contain_text("Invitation accepted")
    expect(cards).to_have_count(0)
    expect(page.get_by_text("No pending invitations.")).to_be_visible()
    page.get_by_role("link", name="Open North Studio").click()
    expect(page.locator(".workspace .badge")).to_have_text("member")
    page.get_by_role("navigation", name="Organization", exact=True).get_by_text("Teams").click()
    expect(page.locator(".team .member")).to_contain_text(address)
    assert page.evaluate("document === window.original")
    recipient.request(DECLINE, 422, INBOX, invitation_id=invitation)
    recipient.request("auth.accept_invitation", 422, ORG, code=token)
    assert sql("SELECT role FROM zidren_memberships WHERE organization_id=? ORDER BY role", north) == [
        ("member",), ("owner",)]
    assert sql("SELECT role FROM zidren_memberships WHERE organization_id=?", south) == [("owner",)]
    assert sql("SELECT organization_id,team_id FROM zidren_team_members") == [(north, team)]
    page.close()


if __name__ == "__main__":
    release = "--release" in sys.argv
    run_accounts_test(check, release=release)
    print("Verified inbox, account isolation, invitation rotation, decline and in-place acceptance passed.")
