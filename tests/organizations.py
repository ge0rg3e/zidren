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
AUDIT = PATH + "/audit"
MEMBERS = PATH + "/members"
TEAMS = PATH + "/teams"
SETTINGS = PATH + "/settings"


def check(app, port, browser):
    owner, peer, admin, stranger, visitor = [Browser(port) for _ in range(5)]
    for client in (owner, peer, admin, stranger, visitor):
        client.request()
    password = secrets.token_hex(16)
    email = "owner@example.invalid"
    recipient = "team@example.invalid"

    def action(client, operation, status=303, **fields):
        route = PATH
        if operation in {"invite_member", "resend_invitation", "revoke_invitation", "change_member_role", "remove_member"}:
            route = MEMBERS
        elif operation in {"create_team", "rename_team", "delete_team", "add_team_member", "remove_team_member"}:
            route = TEAMS
        elif operation in {"leave_organization", "rename_organization"}:
            route = SETTINGS
        return client.request("auth." + operation, status, route, **fields)

    def scalar(sql, *args):
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            return db.execute(sql, args).fetchone()[0]

    def history(organization):
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            return db.execute(
                "SELECT action,actor_email,target FROM zidren_audit_log WHERE organization_id=? ORDER BY id",
                [organization],
            ).fetchall()

    def email_code(send):
        old = set(codes(app))
        send()
        token, = set(codes(app)) - old
        return token

    def verify(client):
        token = email_code(lambda: client.request("auth.request_verification", 303))
        client.request("auth.verify_email", 303, code=token)

    for route in [PATH, MEMBERS, TEAMS, SETTINGS, AUDIT]:
        assert "Sign in to manage organizations" in visitor.request(path=route)
    action(visitor, "create_organization", 403, name="No account")
    for client, address in [(owner, email), (admin, recipient), (stranger, "other@example.invalid")]:
        client.request("auth.sign_up_email", 303, "/register", email=address, password=password)
    peer.request("auth.sign_in_email", 303, email=email, password=password)
    owner.request("auth.create_organization", 403, name="Off route")
    action(owner, "create_organization", 403, name="Cross site", _csrf=visitor.csrf)
    action(owner, "create_organization", 422, name="  ")
    action(owner, "create_organization", name="North")
    north = scalar("SELECT id FROM zidren_organizations WHERE name='North'")
    owner.request("auth.create_team", 403, PATH, organization_id=north, name="Off route")
    owner.request("auth.create_organization", 403, TEAMS, name="Off route")
    uid = scalar("SELECT id FROM zidren_users WHERE email=?", email)
    member = scalar("SELECT id FROM zidren_users WHERE email=?", recipient)
    assert "<form" not in owner.request(path=AUDIT)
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
    action(owner, "rename_organization", 403, organization_id=north, name="Stale form")
    action(owner, "rename_organization", 403, organization_id=south, name="Forged", _csrf=visitor.csrf)
    owner.request("auth.rename_organization", 403, TEAMS, organization_id=south, name="Off route")
    action(peer, "create_team", organization_id=north, name="Engineering")
    action(peer, "create_team", 422, organization_id=north, name="engineering")
    team = scalar("SELECT id FROM zidren_teams WHERE organization_id=?", north)
    action(owner, "delete_team", 403, organization_id=south, team_id=team)
    action(owner, "rename_team", 403, organization_id=south, team_id=team, name="Cross organization")
    action(peer, "rename_team", 422, organization_id=north, team_id=team, name=" ")
    action(owner, "add_team_member", 403, organization_id=south, team_id=team, member_id=uid)
    action(peer, "add_team_member", 403, organization_id=north, team_id=team, member_id=member)
    action(peer, "remove_team_member", 403, organization_id=north, team_id=team, member_id=999999)
    assert history(north) == [
        ("organization.created", email, "North"),
        ("team.created", email, "Engineering"),
    ]
    assert history(south) == [("organization.created", email, "South")]
    assert "Engineering" not in owner.request(path=AUDIT + "?organization_id=" + north)
    assert "Engineering" in peer.request(path=AUDIT)
    for outsider in visitor, stranger:
        assert email not in outsider.request(path=AUDIT)
    assert "Engineering" not in owner.request(path=TEAMS)
    assert "Engineering" in peer.request(path=TEAMS)
    assert "Engineering" not in peer.request()
    if not release:
        verify(owner)
        action(owner, "switch_organization", organization_id=north)

        def invite(client=owner, address=recipient):
            return email_code(lambda: action(client, "invite_member", organization_id=north, email=address))

        stale = invite()
        token = invite(address=recipient.upper())
        action(owner, "rename_organization", 422, organization_id=north, name="Renamed")
        assert "Review pending invitations" in owner.request(path=SETTINGS)
        assert scalar("SELECT code_hash FROM zidren_invitations") == hashlib.sha256(token.encode()).hexdigest()
        assert token not in owner.request(path=MEMBERS)
        action(admin, "accept_invitation", 422, code=stale)
        action(stranger, "accept_invitation", 422, code=token)
        invite_id = scalar("SELECT id FROM zidren_invitations")
        action(owner, "revoke_invitation", organization_id=north, invitation_id=invite_id)
        action(owner, "resend_invitation", 422, organization_id=north, invitation_id=invite_id)
        assert history(north)[-1] == ("invitation.revoked", email, recipient)
        action(admin, "accept_invitation", 422, code=token)
        expired = invite()
        with closing(sqlite3.connect(app / "test.sqlite3")) as db:
            db.execute("UPDATE zidren_invitations SET expires=0")
            db.commit()
        action(admin, "accept_invitation", 422, code=expired)
        action(owner, "resend_invitation", 422, organization_id=north,
               invitation_id=scalar("SELECT id FROM zidren_invitations"))
        token = invite()
        joined = action(admin, "accept_invitation", code=token, role="owner", team_id=team)
        assert scalar("SELECT count(*) FROM zidren_team_members") == 0
        assert "North" in joined and "South" not in joined
        assert "Engineering" in admin.request(path=TEAMS)
        assert "/organizations/audit" not in joined
        assert "Only owners and admins" in admin.request(path=AUDIT)
        assert scalar("SELECT role FROM zidren_memberships WHERE user_id=?", member) == "member"
        action(admin, "accept_invitation", 422, code=token)
        action(admin, "create_team", 403, organization_id=north, name="Unauthorized")
        action(admin, "rename_team", 403, organization_id=north, team_id=team, name="Unauthorized")
        assert "Rename team" not in admin.request(path=TEAMS)
        action(admin, "change_member_role", 403, organization_id=north, member_id=member, role="admin")
        action(owner, "change_member_role", 403, organization_id=north, member_id=member, role="owner")
        hidden = "pending@example.invalid"
        invite(address=hidden)
        assert hidden not in admin.request(path=MEMBERS)
        assert hidden not in admin.request(path=AUDIT + "?role=owner")
        assert hidden in owner.request(path=AUDIT)
        action(owner, "change_member_role", organization_id=north, member_id=member, role="admin")
        events = history(north)
        assert events[-1] == ("member.role_changed", email, recipient + " (member to admin)")
        action(owner, "change_member_role", organization_id=north, member_id=member, role="admin")
        assert history(north) == events
        assert hidden in admin.request(path=AUDIT)
        assert hidden in admin.request(path=MEMBERS)
        action(admin, "rename_organization", 403, organization_id=north, name="Unauthorized")
        action(admin, "rename_team", organization_id=north, team_id=team, name="Platform")
        assert history(north)[-1] == ("team.renamed", recipient, "Engineering → Platform")
        action(admin, "rename_team", organization_id=north, team_id=team, name="Engineering")
        action(admin, "remove_member", 403, organization_id=north, member_id=uid)
        action(admin, "add_team_member", organization_id=north, team_id=team, member_id=member)
        action(admin, "add_team_member", 422, organization_id=north, team_id=team, member_id=member)
        action(admin, "remove_team_member", organization_id=north, team_id=team, member_id=member)
        assert history(north)[-2:] == [
            ("team.member_added", recipient, recipient + " (Engineering)"),
            ("team.member_removed", recipient, recipient + " (Engineering)"),
        ]
        action(admin, "add_team_member", organization_id=north, team_id=team, member_id=member)
        verify(admin)
        invite_id = scalar("SELECT id FROM zidren_invitations WHERE email=?", hidden)
        action(admin, "resend_invitation", 403, organization_id=north, invitation_id=invite_id, _csrf=visitor.csrf)
        email_code(lambda: action(admin, "resend_invitation", organization_id=north, invitation_id=invite_id,
                                  email=recipient, team_id=team))
        assert history(north)[-1] == ("invitation.resent", recipient, hidden)
        assert scalar("SELECT sender FROM zidren_invitations WHERE email=? AND team_id IS NULL", hidden) == member
        action(admin, "resend_invitation", 422, organization_id=north, invitation_id=invite_id)
        cancelled = invite(admin, "other@example.invalid")
        pending = scalar("SELECT id FROM zidren_invitations WHERE email=?", hidden)
        action(owner, "change_member_role", organization_id=north, member_id=member, role="member")
        action(admin, "resend_invitation", 403, organization_id=north, invitation_id=pending)
        assert scalar("SELECT count(*) FROM zidren_invitations WHERE email=?", hidden) == 0
        assert hidden not in admin.request(path=AUDIT)
        action(stranger, "accept_invitation", 422, code=cancelled)
        action(admin, "delete_team", 403, organization_id=north, team_id=team)
        action(owner, "remove_member", organization_id=north, member_id=member)
        assert history(north)[-1] == ("member.removed", email, recipient)
        assert email not in admin.request(path=AUDIT)
        assert "North" not in admin.request(path=PATH)
        assert scalar("SELECT count(*) FROM zidren_team_members") == 0
        assert scalar("SELECT count(*) FROM zidren_active_organizations WHERE user_id=?", member) == 0
        token = invite()
        action(admin, "accept_invitation", code=token)
        action(admin, "leave_organization", organization_id=north)
        assert history(north)[-2:] == [
            ("member.joined", recipient, recipient),
            ("member.left", recipient, recipient),
        ]
        log = owner.request(path=AUDIT)
        assert "Member left" in log
        for secret in (password, owner.csrf, token, cancelled, hashlib.sha256(token.encode()).hexdigest()):
            assert secret not in log and secret not in str(history(north))
        assert "North" not in admin.request(path=PATH)
    action(peer, "delete_team", organization_id=north, team_id=team)
    assert history(north)[-1] == ("team.deleted", email, "Engineering")
    assert "Engineering" not in peer.request(path=TEAMS)
    assert "Engineering" in peer.request(path=AUDIT)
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
    tabs = page.get_by_role("navigation", name="Organization", exact=True)

    def visit(section):
        tabs.get_by_role("link", name=section, exact=True).click()
        expect(tabs.locator('[aria-current="page"]')).to_have_text(section)
        expect(page.get_by_role("heading", level=1)).to_have_text(section)
        assert page.evaluate("document === window.original && document.documentElement.scrollWidth <= innerWidth")

    page.get_by_role("button", name="Switch to North").click()
    expect(page.locator(".workspace")).to_contain_text("North")
    expect(page.locator(".workspace .badge")).to_have_text("owner")
    expect(page.get_by_label("Team name")).to_have_count(0)
    visit("Members")
    expect(page.locator(".member").first).to_contain_text(email)
    directory = page.get_by_role("searchbox", name="Search members and invitations")
    directory.fill("  OWNER@  ")
    expect(page.locator(".member:visible")).to_have_count(1)
    directory.fill("no-match")
    expect(page.locator(".member:visible")).to_have_count(0)
    expect(page.get_by_text("No members match your search.")).to_be_visible()
    for organization in ["South", "North"]:
        page.get_by_text("Switch organization", exact=True).click()
        page.get_by_role("button", name="Switch to " + organization).click()
        expect(page.locator(".workspace")).to_contain_text(organization)
        expect(directory).to_have_value("")
        expect(page.locator(".member:visible")).to_have_count(1)
    expect(page.get_by_label("Team name")).to_have_count(0)
    visit("Settings")
    expect(page.get_by_role("heading", name="Transfer ownership")).to_be_visible()
    visit("Teams")
    expect(page.get_by_text("No teams yet.", exact=False)).to_be_visible()
    page.get_by_label("Team name").fill("Product")
    page.get_by_role("button", name="Create team").click()
    expect(page.locator(".team h2")).to_have_text("Product")
    expect(page.get_by_text("No teams yet.", exact=False)).to_have_count(0)
    empty_roster = page.get_by_text("No members on this team yet.")
    expect(empty_roster).to_be_visible()

    def add_owner():
        page.get_by_label("Organization member").select_option(label=email)
        page.get_by_text("Add to team", exact=True).click()
        expect(page.locator(".team .member")).to_contain_text(email)
        expect(page.locator(".team .position")).to_have_text("1.")
        expect(empty_roster).to_have_count(0)

    add_owner()
    page.get_by_text("Remove from team", exact=True).click()
    page.get_by_role("button", name="Confirm removal").click()
    expect(empty_roster).to_be_visible()
    expect(page.locator(".team .member")).to_have_count(0)
    add_owner()
    assert page.evaluate("document === window.original")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    visit("Audit log")
    selected = page.locator('.filter.active[aria-pressed="true"]')
    expect(selected).to_have_text(["All"])
    events = page.locator(".events article:visible")
    expect(events.first).to_contain_text("Added to team")
    expect(events.first).to_contain_text(email + " (Product)")
    page.get_by_role("button", name="Teams", exact=True).click()
    expect(selected).to_have_text(["Teams"])
    expect(page.locator(".filter:not(.active)")).to_have_count(3)
    expect(events.last).to_contain_text("Team created")
    expect(events.last).to_contain_text("Engineering")
    search = page.get_by_role("searchbox", name="Search audit log")
    search.fill("  pRodUct ")
    expect(events).to_have_count(4)
    page.get_by_role("button", name="Organization", exact=True).click()
    expect(events).to_have_count(0)
    expect(page.get_by_text("No changes match your search.")).to_be_visible()
    clear = page.get_by_role("button", name="Clear filters")
    clear.click()
    expect(search).to_have_value("")
    expect(page.get_by_role("button", name="All", exact=True)).to_have_attribute("aria-pressed", "true")
    expect(selected).to_have_text(["All"])
    expect(clear).to_be_hidden()
    expect(events.first).to_contain_text("Added to team")
    assert page.evaluate("document === window.original")
    page.get_by_role("button", name="Organization", exact=True).click()
    search.fill("OWNER@")
    expect(events.first).to_contain_text("Organization created")
    search.fill("")
    assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
    page.get_by_role("button", name="All", exact=True).click()
    expect(events.last).to_contain_text("Organization created")
    visit("Teams")
    page.get_by_text("Rename team", exact=True).click()
    rename = page.get_by_label("New team name")
    expect(rename).to_have_value("Product")
    rename.fill("Product & Design")
    page.get_by_role("button", name="Save name").click()
    expect(page.locator(".team h2")).to_have_text("Product & Design")
    expect(page.locator(".team .member")).to_contain_text(email)
    visit("Audit log")
    expect(events.first).to_contain_text("Team renamed")
    expect(events.first).to_contain_text("Product → Product & Design")
    page.set_viewport_size({"width": 1280, "height": 850})
    visit("Teams")
    page.get_by_label("Team name", exact=True).fill("Unsaved private team")
    page.get_by_text("Switch organization", exact=True).click()
    page.get_by_role("button", name="Switch to South").click()
    expect(page.locator(".workspace")).to_contain_text("South")
    expect(page.locator(".team")).to_have_count(0)
    expect(page.get_by_text("No teams yet.", exact=False)).to_be_visible()
    expect(page.get_by_label("Team name")).to_have_value("")
    visit("Audit log")
    expect(events).to_have_count(1)
    expect(events.first).to_contain_text("South")
    page.get_by_role("button", name="Teams", exact=True).click()
    expect(page.get_by_text("No changes in this category.")).to_be_visible()
    search.fill("missing")
    expect(page.get_by_text("No changes match your search.")).to_be_visible()
    expect(page.get_by_text("No changes in this category.")).to_be_hidden()
    clear.click()
    expect(events).to_have_count(1)
    assert page.evaluate("document === window.original")
    visit("Overview")
    page.get_by_text("Create organization", exact=True).first.click()
    page.get_by_label("Organization name").fill("Test Workspace")
    page.get_by_role("button", name="Create organization").click()
    expect(page.locator(".workspace")).to_contain_text("Test Workspace")
    visit("Settings")
    display = page.get_by_label("Display name")
    expect(display).to_have_value("Test Workspace")
    display.fill("  New Workspace  ")
    page.get_by_role("button", name="Save name").click()
    expect(page.locator(".workspace")).to_contain_text("New Workspace")
    expect(display).to_have_value("New Workspace")
    visit("Audit log")
    expect(events.first).to_contain_text("Organization renamed")
    expect(events.first).to_contain_text("Test Workspace → New Workspace")
    assert page.evaluate("document === window.original")
    assert not errors, errors
    page.close()


if __name__ == "__main__":
    release = "--release" in sys.argv
    run_accounts_test(check, release=release)
    print("Organizations, roles, audit isolation, team history and in-place navigation passed.")
