"""Exercise Accounts with isolated sessions, tenant boundaries and the local inbox."""
import hashlib
import secrets
import sqlite3
import sys
from contextlib import closing

from playwright.sync_api import expect
from auth_recovery import run_accounts_test
from recovery import codes
from studio import Browser

PATH = "/organizations"


def check(app, port, browser):
    owner, peer, admin, stranger, visitor = [Browser(port) for _ in range(5)]
    for client in (owner, peer, admin, stranger, visitor):
        client.request()
    password = secrets.token_hex(16)
    email = "owner@example.invalid"
    recipient = "team@example.invalid"

    def action(client, operation, status=303, **fields):
        return client.request("auth." + operation, status, PATH, **fields)

    def scalar(sql, *args):
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            return db.execute(sql, args).fetchone()[0]

    def email_code(send):
        old = set(codes(app))
        send()
        token, = set(codes(app)) - old
        return token

    def verify(client):
        token = email_code(lambda: client.request("auth.request_verification", 303))
        client.request("auth.verify_email", 303, code=token)

    action(visitor, "create_organization", 403, name="No account")
    for client, address in [(owner, email), (admin, recipient), (stranger, "other@example.invalid")]:
        client.request("auth.sign_up_email", 303, "/register", email=address, password=password)
    peer.request("auth.sign_in_email", 303, email=email, password=password)
    owner.request("auth.create_organization", 403, name="Off route")
    action(owner, "create_organization", 403, name="Cross site", _csrf=visitor.csrf)
    action(owner, "create_organization", 422, name="  ")
    action(owner, "create_organization", name="North")
    north = scalar("SELECT id FROM zidren_organizations WHERE name='North'")
    uid = scalar("SELECT id FROM zidren_users WHERE email=?", email)
    member = scalar("SELECT id FROM zidren_users WHERE email=?", recipient)
    action(owner, "leave_organization", 403, organization_id=north)
    action(owner, "change_member_role", 403, organization_id=north, member_id=uid, role="member")
    action(owner, "remove_member", 403, organization_id=north, member_id=uid)
    action(owner, "invite_member", 422, organization_id=north, email=recipient)
    assert "North" not in stranger.request(path=PATH)
    action(stranger, "switch_organization", 403, organization_id=north)
    action(stranger, "create_team", 403, organization_id=north, name="Bad")
    action(peer, "create_team", 403, organization_id=north, name="No selection")
    action(peer, "switch_organization", organization_id=north)
    action(owner, "create_organization", name="South")
    south = scalar("SELECT id FROM zidren_organizations WHERE name='South'")
    action(owner, "create_team", 403, organization_id=north, name="Stale form")
    action(peer, "create_team", organization_id=north, name="Engineering")
    action(peer, "create_team", 422, organization_id=north, name="engineering")
    team = scalar("SELECT id FROM zidren_teams WHERE organization_id=?", north)
    action(owner, "delete_team", 403, organization_id=south, team_id=team)
    action(owner, "add_team_member", 403, organization_id=south, team_id=team, member_id=uid)
    action(peer, "add_team_member", 403, organization_id=north, team_id=team, member_id=member)
    assert "Engineering" not in owner.request(path=PATH)
    assert "Engineering" in peer.request(path=PATH)
    assert "Engineering" not in peer.request()
    if not release:
        verify(owner)
        action(owner, "switch_organization", organization_id=north)

        def invite(client=owner, address=recipient):
            return email_code(lambda: action(client, "invite_member", organization_id=north, email=address))

        stale = invite()
        token = invite(address=recipient.upper())
        assert scalar("SELECT code_hash FROM zidren_invitations") == hashlib.sha256(token.encode()).hexdigest()
        assert token not in owner.request(path=PATH)
        action(admin, "accept_invitation", 422, code=stale)
        action(stranger, "accept_invitation", 422, code=token)
        invite_id = scalar("SELECT id FROM zidren_invitations")
        action(owner, "revoke_invitation", organization_id=north, invitation_id=invite_id)
        action(admin, "accept_invitation", 422, code=token)
        expired = invite()
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            db.execute("UPDATE zidren_invitations SET expires=0")
            db.commit()
        action(admin, "accept_invitation", 422, code=expired)
        token = invite()
        joined = action(admin, "accept_invitation", code=token, role="owner")
        assert "Engineering" in joined and "South" not in joined
        assert scalar("SELECT role FROM zidren_memberships WHERE user_id=?", member) == "member"
        action(admin, "accept_invitation", 422, code=token)
        action(admin, "create_team", 403, organization_id=north, name="Unauthorized")
        action(admin, "change_member_role", 403, organization_id=north, member_id=member, role="admin")
        action(owner, "change_member_role", 403, organization_id=north, member_id=member, role="owner")
        hidden = "pending@example.invalid"
        invite(address=hidden)
        assert hidden not in admin.request(path=PATH)
        action(owner, "change_member_role", organization_id=north, member_id=member, role="admin")
        assert hidden in admin.request(path=PATH)
        action(admin, "remove_member", 403, organization_id=north, member_id=uid)
        action(admin, "add_team_member", organization_id=north, team_id=team, member_id=member)
        action(admin, "add_team_member", 422, organization_id=north, team_id=team, member_id=member)
        action(admin, "remove_team_member", organization_id=north, team_id=team, member_id=member)
        action(admin, "add_team_member", organization_id=north, team_id=team, member_id=member)
        verify(admin)
        cancelled = invite(admin, "other@example.invalid")
        action(owner, "change_member_role", organization_id=north, member_id=member, role="member")
        action(stranger, "accept_invitation", 422, code=cancelled)
        action(admin, "delete_team", 403, organization_id=north, team_id=team)
        action(owner, "remove_member", organization_id=north, member_id=member)
        assert "North" not in admin.request(path=PATH)
        assert scalar("SELECT count(*) FROM zidren_team_members") == 0
        assert scalar("SELECT count(*) FROM zidren_active_organizations WHERE user_id=?", member) == 0
        token = invite()
        action(admin, "accept_invitation", code=token)
        action(admin, "leave_organization", organization_id=north)
        assert "North" not in admin.request(path=PATH)
    action(peer, "delete_team", organization_id=north, team_id=team)
    assert scalar("SELECT count(*) FROM zidren_teams") == 0

    page = browser.new_page(viewport={"width": 375, "height": 780})
    page.set_default_timeout(12000)
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.goto(f"http://127.0.0.1:{port}/")
    page.evaluate("window.original = document")
    page.get_by_label("Email").fill(email)
    page.get_by_label("Password", exact=True).fill(password)
    page.get_by_role("button", name="Sign in").click()
    page.get_by_role("link", name="Organizations").click()
    page.locator(".switch").filter(has_text="North").get_by_role("button").click()
    page.get_by_label("Team name").fill("Product")
    page.get_by_role("button", name="Create team").click()
    expect(page.locator(".team h4")).to_have_text("Product")
    page.get_by_label("Organization member").select_option(label=email)
    page.get_by_text("Add to team", exact=True).click()
    expect(page.locator(".team .member")).to_contain_text(email)
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_label("Team name").fill("Unsaved private team")
    page.locator(".switch").filter(has_text="South").get_by_role("button").click()
    expect(page.locator(".team")).to_have_count(0)
    expect(page.get_by_label("Team name")).to_have_value("")
    assert page.evaluate("document === window.original")
    assert not errors, errors
    page.close()


if __name__ == "__main__":
    release = "--release" in sys.argv
    run_accounts_test(check, release=release)
    print("Organizations, roles, membership isolation, teams and in-place navigation passed.")
