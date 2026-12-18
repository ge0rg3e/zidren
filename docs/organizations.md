# Organizations and teams

Each session selects one active organization. Teams group members without granting extra permissions.

## Try it locally

Run `zidren dev` in `examples/auth`. Register, then read the verification code with `zidren mail examples/auth` from the repository root. Create an organization and invite a second account. Use separate browser profiles to test both roles.

Before inviting members in production, run the executable’s `migrate` command and configure SMTP.

## Create and switch

A permanent account can create an organization and becomes its owner. Creating, joining or switching sets the active organization for every tab sharing that session. New sessions start without a selection.

**Client**

```svelte
{#if auth.signed_in && !auth.session.guest}
  <form action={auth.create_organization}>
    <label>Organization name <input name="name" maxlength="80" required /></label>
    <button>Create organization</button>
  </form>
  {#each auth.organizations as org (org.id)}
    {#if org.active}
      <strong>{org.name} ({org.role})</strong>
    {:else}
      <form action={auth.switch_organization}>
        <input type="hidden" name="organization_id" value={org.id} />
        <button>Switch to {org.name}</button>
      </form>
    {/if}
  {/each}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the create action
let id = ctx.auth_mut().create_organization(&name)?;
// In the switch action
ctx.auth_mut().switch_organization(&organization_id)?;
```

Guard `auth.organization` with `auth.has_organization`.

## Invite a member

A verified owner or admin can invite an address to the active organization. Set `team_id` to include a team. The recipient joins as a member using the inbox or a single-use code valid for 15 minutes.

**Resend** uses `organization_id` and `invitation_id`. Queue acceptance replaces the sender and code while preserving the address and team. Queue failure keeps the old code. Later SMTP failure does not restore it.

Revocation, replacement or loss of the sender’s role invalidates the invite. Sends and resends share eight attempts per sender per five minutes.

**Client**

```zidren
{#if auth.has_organization && auth.organization.role != "member"}
  {#if auth.mail_enabled && auth.session.email_verified}
    <form action={auth.invite_member}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <label>Email <input type="email" name="email" required /></label>
      <label>Team (optional)
        <select name="team_id">
          <option value="">Organization only</option>
          {#each auth.organization.teams as team}
            <option value={team.id}>{team.name}</option>
          {/each}
        </select>
      </label>
      <button>Invite member</button>
    </form>
    {#each auth.organization.invitations as invite (invite.id)}
      <form action={auth.resend_invitation}>
        <input type="hidden" name="organization_id" value={auth.organization.id} />
        <input type="hidden" name="invitation_id" value={invite.id} />
        <button>Resend invitation to {invite.email}</button>
      </form>
    {/each}
  {/if}
{/if}
{#if auth.signed_in && !auth.session.guest}
  <form action={auth.accept_invitation}>
    <label>Invitation code <input name="code" autocomplete="one-time-code" required /></label>
    <button>Join organization</button>
  </form>
{/if}
```

**Server**

```rust
// In the sender's action
if team_id.is_empty() {
    ctx.auth_mut().invite_member(&organization_id, &email)?;
} else {
    ctx.auth_mut().invite_to_team(&organization_id, &team_id, &email)?;
}
// In a separate resend action
ctx.auth_mut().resend_invitation(&organization_id, &invitation_id)?;
// In the recipient's action
let joined_id = ctx.auth_mut().accept_invitation(&code)?;
```

## Invitation inbox

Verified recipients can accept or decline in **Invitation inbox** before joining. Otherwise verify the address or choose **Join with a code**.

**Client**

```zidren
{#each auth.pending_invitations as invite (invite.id)}
  <article>
    <h2>{invite.organization_name}</h2>
    {#if invite.team_name != ""}<p>Team &middot; {invite.team_name}</p>{/if}
    <p>Invited by {invite.sender_email}. Expires {invite.expires_at} UTC.</p>
    <form action={auth.accept_pending_invitation}>
      <input type="hidden" name="invitation_id" value={invite.id} />
      <button>Accept invitation</button>
    </form>
    <form action={auth.decline_invitation}>
      <input type="hidden" name="invitation_id" value={invite.id} />
      <button>Decline</button>
    </form>
  </article>
{/each}
```

**Server**

```rust
// In a loader
let invitations = ctx.auth().pending_invitations()?;
// In the accept action
let joined_id = ctx.auth_mut().accept_pending_invitation(&invitation_id)?;
// In the decline action
ctx.auth_mut().decline_invitation(&invitation_id)?;
```

Zidren takes the team from the stored invitation. Memberships and audit events commit together. A failed transaction leaves the invitation valid until expiry.

## Manage teams

Choose **Add to team** for existing members. Removing an organization member clears their team memberships and active selections there.

**Client**

```svelte
{#if auth.has_organization}
  {#each auth.organization.teams as team (team.id)}
    <h3>{team.name}</h3>
    {#each team.members as person (person.id)}
      <p>{person.email}</p>
    {/each}
  {/each}
  {#if auth.organization.role != "member"}
    <form action={auth.create_team}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <label>Team name <input name="name" maxlength="80" required /></label>
      <button>Create team</button>
    </form>
  {/if}
{/if}
```

**Server**

```rust
let team_id = ctx.auth_mut().create_team(&organization_id, &name)?;
ctx.auth_mut().add_team_member(&organization_id, &team_id, member_id)?;
```

## Rename an organization or team

Owners can rename the organization. Owners and admins can rename teams. Use 1–80 trimmed characters without control characters and unique team names. Resolve pending invitations for the affected organization or team first.

**Client**

```svelte
{#if auth.has_organization && auth.organization.role == "owner"}
  <form action={auth.rename_organization}>
    <input type="hidden" name="organization_id" value={auth.organization.id} />
    <label>Display name <input name="name" value={auth.organization.name} maxlength="80" required /></label>
    <button>Save name</button>
  </form>
{/if}
```

For `auth.rename_team` include `team_id`.

**Server**

```rust
// In the organization settings action
ctx.auth_mut().rename_organization(&organization_id, &name)?;
// In the team settings action
ctx.auth_mut().rename_team(&organization_id, &team_id, &name)?;
```

## Roles and actions

Members can see emails and rosters. Owners and admins can also search pending invitations. Pass the organization ID first in Rust.

| Form action | Additional fields | Who can use it |
| --- | --- | --- |
| `auth.rename_organization` | `name` | Owner |
| `auth.rename_team` | `team_id`, `name` | Owner or admin |
| `auth.resend_invitation` | `invitation_id` | Owner or admin with a verified email and mail enabled |
| `auth.revoke_invitation` | `invitation_id` | Owner or admin |
| `auth.change_member_role` | `member_id`, `role` | Owner can assign `admin` or `member` |
| `auth.remove_member` | `member_id` | Owner can remove admins or members. Admins can remove members |
| `auth.leave_organization` | None | Admin or member |
| `auth.add_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.remove_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.delete_team` | `team_id` | Owner or admin |

Transfer ownership before leaving. Deleting a team cancels its invitations but preserves organization membership.

## Transfer ownership

1. Both accounts must have verified emails and select the same organization. As owner, choose an admin under **Settings** and request a code.

2. Verify the recipient in the email. Confirm the offer in the requesting session and stay signed in.

3. The admin accepts or declines in **Settings**. Each account supplies its own second factor if enabled. Keep the owner’s email code private.

The offer expires 15 minutes after the request. Cancellation, recipient removal or demotion, or ending the owner’s session invalidates it. Acceptance makes the admin the sole owner and the previous owner an admin.

**Client**

```svelte
{#if auth.has_organization && auth.organization.role == "admin"}
  {#if auth.organization.transfer.status == "offered"}
    <form action={auth.accept_ownership_transfer}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <input type="hidden" name="transfer_id" value={auth.organization.transfer.id} />
      <p>Become the owner of {auth.organization.name}?</p>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="factor_code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Accept ownership</button>
    </form>
  {/if}
{/if}
```

**Server**

```rust
use zidren_actions::{Context, Result};

pub fn accept(ctx: &mut Context, org: &str, transfer: &str, factor_code: &str) -> Result<()> {
    ctx.auth_mut().accept_ownership_transfer(org, transfer, factor_code)
}
```

Pass the organization ID first and an empty `factor_code` when 2FA is off.

| Form action | Additional fields | Caller |
| --- | --- | --- |
| `auth.request_ownership_transfer` | `member_id` | Owner |
| `auth.confirm_ownership_transfer` | `transfer_id`, `code`, `factor_code` | Owner in the initiating session |
| `auth.cancel_ownership_transfer` | `transfer_id` | Owner |
| `auth.accept_ownership_transfer` | `transfer_id`, `factor_code` | Selected admin |
| `auth.decline_ownership_transfer` | `transfer_id` | Selected admin |

## Audit log

Owners and admins can filter the latest 100 events by category, actor email or target under **Audit log**.

**Client**

```svelte
{#each auth.organization_audit_log as event (event.id)}
  <article>
    <strong>{event.action}</strong>
    <p>{event.target}</p>
    <small>By {event.actor} · {event.created_at} UTC</small>
  </article>
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let events = ctx.auth().organization_audit_log()?;
    Ok(json!({ "events": events }))
}
```

| Category | Actions |
| --- | --- |
| `organization` | `organization.created`, `organization.renamed`, `ownership.requested`, `ownership.offered`, `ownership.cancelled`, `ownership.declined`, `ownership.transferred` |
| `people` | `member.invited`, `invitation.resent`, `invitation.revoked`, `invitation.declined`, `member.joined`, `member.role_changed`, `member.removed`, `member.left` |
| `teams` | `team.created`, `team.renamed`, `team.member_added`, `team.member_removed`, `team.deleted` |

Plan retention for historical email addresses and team names. Older actions are not backfilled.

## Protect application data

Pass the organization ID shown on the form and the minimum role to `ctx.with_organization`. It checks the current session, selection and membership inside the transaction, rejecting stale forms after a switch.

```rust
use zidren_actions::{Context, Result, organizations::Role};

pub fn add_project(ctx: &mut Context, expected_id: &str, name: &str) -> Result<()> {
    ctx.with_organization(expected_id, Role::Admin, |tx, org| {
        tx.execute(
            "INSERT INTO projects (organization_id, name) VALUES (?1, ?2)",
            [org.id.as_str(), name],
        )?;
        Ok(())
    })
}
```

Scope all queries by tenant. Use the supplied transaction for atomic writes. Separate ORM connections need their own checks. Remote storage supports a subset of SQLite syntax.
