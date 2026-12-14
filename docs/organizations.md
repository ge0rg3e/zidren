# Organizations and teams

One account can belong to several organizations. Each session has its own active organization. Teams group people inside an organization and grant no additional permissions.

## Try it locally

1. Run `zidren dev` in [examples/auth](../examples/auth). Open the URL printed by the server, register and request a verification code. Run `zidren mail examples/auth` from the repository root and enter the code to verify your email.
2. Open [Organizations](../examples/auth/app/routes/organizations/page.zidren) and choose **Create organization**. Under **Teams**, create a team. Open **Members**, enter a second address and select the team before sending the invitation. Read the invitation code with the same command.
3. In a private browser window, register with the invited address. Verify the address, then open **Invitation inbox** and choose **Accept invitation**. You can also use **Join with a code** under **Organizations**.
4. Back in the first window, open **Teams** to see the new member on the roster.

Development creates local SQLite tables automatically. For [remote identities](orm.md#unified-storage), run `zidren db migrate` before starting the server. In production, run the new binary's `migrate` command and configure [SMTP delivery](full-stack.md#email-and-recovery). Existing invitations remain organization-only after migration. The local mail preview is available only in development on loopback.

## Create and switch

A signed-in, permanent account can create an organization. The creator becomes its owner. Creating, joining or switching selects the organization for this session and clears page drafts on enhanced form submissions. Separate logins can select different organizations. Tabs sharing one cookie share the selection.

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

Read `ctx.auth().list_organizations()?` for the switcher and `ctx.auth().active_organization()?` for the current selection. A new session starts with no selection. In templates, guard `auth.organization` with `auth.has_organization`.

## Invite a member

Owners and admins with verified email addresses can send invitations. The recipient signs in with the invited address and has 15 minutes to accept through the invitation inbox or with the single-use email code. Joining grants the member role. A new invitation to the same address in the same organization replaces the previous code. Revoking the invitation, removing the sender or demoting them to member also invalidates it.

To add a new member to a team on acceptance, include the optional `team_id` in `auth.invite_member`. Leave it empty or omit it for an organization-only invitation. Sending another invitation replaces the code and the team selection. The team must belong to the active organization.

Under **Members → Pending invitations**, choose **Resend invitation** to keep the same email address and team. Send only `organization_id` and `invitation_id`. Zidren looks up the recipient and team in the active organization and records the verified owner or admin who resends as the new sender.

Once the local inbox or mail queue accepts the message, the new ID and code replace the old ones and expire in 15 minutes. A queue error leaves the original invitation intact. A later SMTP delivery failure does not restore the old code. Sends and resends share a limit of eight attempts per sender every five minutes.

Only pending invitations can be resent. If the invitation expired, was revoked, declined or replaced, refresh the list before sending a new invitation. If the recipient already joined, manage their access under **Members**.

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

In Accounts, open **Invitation inbox** from your account page. A verified recipient can accept or decline an invitation without copying a code. The inbox works even before the recipient joins an organization. If the address is unverified, use **Organizations** and **Join with a code** or verify the address first.

Use `auth.pending_invitations` for invitations sent to the signed-in user. Use `auth.organization.invitations` for invitations sent by the active organization. Zidren loads the personal inbox only on routes that reference it. Signed-out users, guests and accounts without a verified address get an empty list.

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

Both actions take only `invitation_id`. The server checks the live session, verified recipient, expiry and sender's current permissions before consuming the invitation. Either response also invalidates the email code. Accepting grants the member role and selects that organization for the session. Declining preserves the current selection and records the recipient's email in the organization's audit log.

Both invitation lists expose `team_name`, an empty string for organization-only invitations. Whether the recipient accepts from the inbox or uses a code, the server takes the team from the stored invitation. It creates both memberships and writes the `member.joined` and `team.member_added` audit events in one transaction. If a step fails, the invitation remains usable until it expires.

## Manage teams

Use **Add to team** for existing members. To invite someone new, choose the team under **Members**. Team names must be unique within the organization. Removing a member from the organization also clears their team memberships and active selections there.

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

Owners can edit the organization name under **Settings**. Owners and admins can open **Teams**, expand **Rename team** and save a new name. IDs, roles, team rosters and active selections stay the same.

Zidren trims the name and accepts 1 to 80 characters without control characters. Team names must remain unique within the organization. Saving the current name leaves the audit log unchanged. A change records the old and new names in the same transaction.

Invitation and ownership emails identify the organization by name. Before renaming an organization, finish or cancel any ownership transfer and resolve pending invitations. Before renaming a team, resolve invitations for that team. You can revoke invitations under **Members** or wait for them to expire.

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

For `auth.rename_team`, also submit `team_id` and set the input value to the team's current name.

**Server**

```rust
// In the organization settings action
ctx.auth_mut().rename_organization(&organization_id, &name)?;
// In the team settings action
ctx.auth_mut().rename_team(&organization_id, &team_id, &name)?;
```

## Roles and actions

In Accounts, use **Members** to search by email. Owners and admins can search pending invitations in the same field. The filter survives in-place actions such as resending an invitation and resets when you switch organizations.

All members can read the directory, including member emails and team rosters. Only owners and admins see pending invitations. A route using `auth.organization` loads the entire active directory, even if it displays just the name. Use `auth.organizations` for a lightweight switcher. Rust handlers can read the full directory with `ctx.auth().organization_directory()?`.

Each action below also requires `organization_id`. Call the matching method on `ctx.auth_mut()` with the organization ID first. Use `zidren_actions::organizations::Role` for roles in Rust.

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

An owner must transfer ownership before leaving the organization. Deleting a team cancels its pending invitations and leaves existing organization memberships intact.

## Transfer ownership

Both accounts need verified email addresses. In the [Accounts demo](../examples/auth/app/components/OwnershipTransfer.zidren), sign in with each account in a separate browser profile. Open **Organizations** and select the same organization in each profile.

1. As owner, open **Members**. If the recipient needs admin access, expand **Manage** beside their email and choose **Make admin**. Open **Settings**, expand **Choose a new owner**, select their email and choose **Email me a transfer code**.
2. Check the recipient and organization in the message sent to the owner. During local development, run `zidren mail examples/auth` from the framework directory. Enter the code in the session that requested it. Select **Confirm transfer offer** and keep that session signed in.
3. As the chosen admin, open **Settings** or follow **Review your ownership offer** from **Overview**. Choose **Accept ownership** or **Decline transfer**. The admin does not need the owner's email code.

The entire flow expires 15 minutes after the request. Confirmation and acceptance each require that account's own authenticator or recovery code when 2FA is enabled. The owner can cancel until acceptance. Removing or demoting the recipient, ending the initiating session or letting it expire invalidates the transfer.

> **After acceptance** The administrator becomes the only owner. The previous owner becomes an admin and can be removed by the new owner. Other memberships and team assignments stay unchanged.

Read `auth.organization.transfer` inside the active organization branch. Its `status` is an empty string when no transfer is visible, `confirm` for the owner awaiting email confirmation, or `offered` for the owner and selected admin. The object also contains `id`, `owner_email`, `recipient_email` and `expires_at` (UTC). The transfer ID identifies the offer and is separate from the private email code.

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

Every action requires `organization_id`. Rust methods on `ctx.auth_mut()` take the organization ID first, followed by the fields below in order. Pass an empty string for `factor_code` when 2FA is off. In Rust, read the current transfer through `ctx.auth().organization_directory()?` and the directory's `transfer` field.

| Form action | Additional fields | Caller |
| --- | --- | --- |
| `auth.request_ownership_transfer` | `member_id` | Owner |
| `auth.confirm_ownership_transfer` | `transfer_id`, `code`, `factor_code` | Owner in the initiating session |
| `auth.cancel_ownership_transfer` | `transfer_id` | Owner |
| `auth.accept_ownership_transfer` | `transfer_id`, `factor_code` | Selected admin |
| `auth.decline_ownership_transfer` | `transfer_id` | Selected admin |

## Audit log

Open **Organizations**, select an organization you own or administer and choose [Audit log](../examples/auth/app/routes/organizations/audit/page.zidren). Create a team or invite someone to see the new event. Search by actor email or event target, such as a team name. The search combines with the category buttons and covers the latest 100 events.

Use `auth.organization_audit_log` on a dedicated page. Zidren loads the log only for routes that reference this field, including through a component or layout. The server checks the current session, selected organization and role together. Members, signed-out visitors and sessions without a selection receive an empty list. A role change takes effect on the next request.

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

Each `AuditEvent` has an organization-local `id`, a UTC timestamp (`created_at`), the actor's email, a display target, an action and a category. Events appear newest first.

| Category | Actions |
| --- | --- |
| `organization` | `organization.created`, `organization.renamed`, `ownership.requested`, `ownership.offered`, `ownership.cancelled`, `ownership.declined`, `ownership.transferred` |
| `people` | `member.invited`, `invitation.resent`, `invitation.revoked`, `invitation.declined`, `member.joined`, `member.role_changed`, `member.removed`, `member.left` |
| `teams` | `team.created`, `team.renamed`, `team.member_added`, `team.member_removed`, `team.deleted` |

An invitation entry means the local inbox or mail queue accepted the message. SMTP delivery can still fail. The log covers built-in organization changes only. Switching organizations, signing in and custom application writes do not create events.

> **Storage** The 100-event limit applies to reads. The identity store keeps earlier rows, including historical email addresses and team names, until you remove them or delete the organization. Plan retention for this data. Run the new binary's `migrate` command before serving an existing production database. Earlier actions are not backfilled.

## Protect application data

Include the organization ID shown when the form was rendered. In your own Rust action, pass it to `ctx.with_organization` along with the minimum role. Zidren checks the live session, current selection and membership in the same transaction as the closure. A form from a tab showing a previous organization fails the check. Returning an error rolls back the transaction.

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

Create the `projects` table in an application migration. Filter reads, updates and deletes by the authorized organization ID too. The transaction covers the configured [identity store](orm.md#unified-storage). Closures now receive `&zidren_actions::identity::Transaction<'_>`. If you annotated a SQLite transaction explicitly, remove that annotation and use the inferred type. Use static SQL with numbered parameters (`?1`, `?2`) and portable integer, text or binary values. Keep SQL simple. The remote adapter supports the framework's statement subset and does not translate arbitrary SQLite syntax. Queries through a separate ORM connection need their own tenant filters and transaction handling.
