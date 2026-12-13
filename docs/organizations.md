# Organizations and teams

One account can belong to several organizations. Each session has its own active organization. Teams group people inside an organization and grant no additional permissions.

## Try it locally

1. Run `zidren dev` in [examples/auth](../examples/auth). Open the URL printed by the server, register and request a verification code. Run `zidren mail examples/auth` from the repository root and enter the code to verify your email.
2. Open [Organizations](../examples/auth/app/routes/organizations/page.zidren), create an organization and invite a second address. Read invitation codes with the same command.
3. In a private browser window, register with the invited address. Open **Organizations**, paste the invitation code and choose **Join organization**.
4. Back in the first window, reopen **Organizations** to see the new member. Create a team and add the member.

Development applies the tables automatically. In production, run the new binary's `migrate` command and configure [SMTP delivery](full-stack.md#email-and-recovery). The local inbox is available only in development on loopback.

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

Owners and admins with verified email addresses can send invitations. The recipient signs in with the invited address and submits the single-use code within 15 minutes. Joining grants the member role. A new invitation to the same address in the same organization replaces the previous code. Revoking the invitation, removing the sender or demoting them to member also invalidates it.

**Client**

```svelte
{#if auth.has_organization && auth.organization.role != "member"}
  {#if auth.mail_enabled && auth.session.email_verified}
    <form action={auth.invite_member}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <label>Email <input type="email" name="email" required /></label>
      <button>Invite member</button>
    </form>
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
ctx.auth_mut().invite_member(&organization_id, &email)?;
// In the recipient's action
let joined_id = ctx.auth_mut().accept_invitation(&code)?;
```

## Manage teams

Only existing organization members can join a team. Team names must be unique within the organization. Removing a member from the organization also clears their team memberships and active selections there.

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

## Roles and actions

All members can read the directory, including member emails and team rosters. Only owners and admins see pending invitations. A route using `auth.organization` loads the entire active directory, even if it displays just the name. Use `auth.organizations` for a lightweight switcher. Rust handlers can read the full directory with `ctx.auth().organization_directory()?`.

Each action below also requires `organization_id`. Call the matching method on `ctx.auth_mut()` with the organization ID first. Use `zidren_actions::organizations::Role` for roles in Rust.

| Form action | Additional fields | Who can use it |
| --- | --- | --- |
| `auth.revoke_invitation` | `invitation_id` | Owner or admin |
| `auth.change_member_role` | `member_id`, `role` | Owner can assign `admin` or `member` |
| `auth.remove_member` | `member_id` | Owner can remove admins or members. Admins can remove members |
| `auth.leave_organization` | None | Admin or member |
| `auth.add_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.remove_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.delete_team` | `team_id` | Owner or admin |

The owner cannot leave, be removed or transfer ownership. Team deletion leaves organization memberships intact.

## Protect application data

Include the organization ID shown when the form was rendered. In your own Rust action, pass it to `ctx.with_organization` along with the minimum role. Zidren checks the live session, current selection and membership under the same SQLite write lock as the closure. A form from a tab showing a previous organization fails the check. Returning an error rolls back the transaction.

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

Create the `projects` table in an application migration. Filter reads, updates and deletes by the authorized organization ID too. The transaction covers Zidren's local SQLite database. Queries through a separate ORM connection need their own tenant filters and transaction handling.
