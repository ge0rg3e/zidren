# Rust Context

Every native route receives a `Context`. Page loaders and [API methods](/docs/api.md) take `&Context`. A page action receives `&mut Context`, an action name and a `&Form`.

The CLI generates `HttpContext` for HTTP-only handlers. It supports parameters, queries, forms, redirects, notices, cache and jobs. SQL, account, storage and payment helpers are available in [database builds](/docs/cache.md#automatic-selection).

## Request data

| Field or method | Result |
| --- | --- |
| `ctx.params.get("id")` | Optional decoded string from a dynamic route segment |
| `ctx.query.get("q")` | First decoded query value or None |
| `ctx.query.all("tag")` | All values in request order, including duplicates |
| `ctx.user.as_ref()` | Optional signed-in identity with id and email |
| `ctx.jobs().schedule_status(key)?` | [Read application-wide schedule metadata](/docs/scheduler.md#read-schedule-status) |
| `ctx.mail()` | [Send text, HTML or a template with dynamic props](/docs/mail.md#send-from-rust) |
| `ctx.mail_enabled()`, `ctx.mail_preview()` | Check delivery configuration and [local preview mode](/docs/mail.md#local-inbox) |
| `ctx.cache()` | [Read, replace and expire JSON values](/docs/cache.md#cache-api) in memory, Redis or SQL |
| `ctx.jobs()` | [Queue jobs and read their status](/docs/jobs.md#read-and-control-jobs) |
| `ctx.payments()` | [Plan checks and limits](/docs/payments/stripe.md#plan-access-and-limits) for individuals and organizations |
| `ctx.stripe()` | [Stripe Checkout, billing and subscriptions](/docs/payments/stripe.md#rust-api) for the current account |
| `ctx.db` | Local SQLite connection for [direct SQL](/docs/database.md) in the default storage mode |
| `ctx.orm` | [Model queries](/docs/orm.md) on the configured driver |
| `ctx.orm.driver()` | sqlite, postgres, mysql or mariadb |

For `app/routes/api/tasks/[id]/api.rs`, the ID comes from the URL. This example uses the local Studio schema. Check the owner in the SQL query so another user's task cannot be read.

```rust
use zidren_actions::{Context, Data, Error, Result, json};
use zidren_actions::rusqlite::OptionalExtension;

pub fn get(ctx: &Context) -> Result<Data> {
    let owner = ctx.require_user()?.id;
    let id: i64 = ctx.params["id"].parse().map_err(|_| Error::NotFound)?;
    let title: String = ctx.db.query_row(
        "SELECT title FROM tasks WHERE owner=?1 AND id=?2",
        (owner, id),
        |row| row.get(0),
    ).optional()?.ok_or(Error::NotFound)?;
    Ok(json!({"id": id, "title": title}))
}
```

## Identity and mail

| Method | Behavior |
| --- | --- |
| `ctx.require_user()?` | Return the identity or fail with 403 |
| `ctx.require_role(Role::Admin)?` | Require an admin or owner in the active [organization](/docs/authentication/organizations.md) |
| `ctx.auth().get_session()?` | Return an optional session with the user, email verification and guest status |
| `ctx.auth().providers()` | Return the enabled sign-in options for a page |
| `ctx.auth().list_sessions()?` | [List active sessions](/docs/sessions.md#manage-active-sessions) for the current account |
| `ctx.auth_mut().revoke_session(&id)?` | End one other session by its public ID |
| `ctx.auth_mut().revoke_other_sessions()?` | End every other active session and return the count |
| `ctx.auth_mut().change_password(current, new)?` | [Change a password](/docs/authentication/email-password.md#change-password) and rotate the session |
| `ctx.auth_mut()` | [Register, sign in and sign out](/docs/authentication/email-password.md) in a form action |
| `ctx.is_guest()?` | Check whether this identity belongs to a guest |
| `ctx.register(email, password)?` | Create an account and sign in |
| `ctx.login(email, password)?` | Check credentials and rotate the session |
| `ctx.guest()?` | Start a guest workspace from a signed-out session |
| `ctx.logout()?` | End the session and delete guest records |
| `ctx.mail_enabled()` | Check whether delivery or local preview is enabled |
| `ctx.mail_preview()` | Check whether mail is written to the local inbox |
| `ctx.request_verification()?` | Request a code for the current registered user |
| `ctx.verify_email(code)?` | Redeem a verification code |
| `ctx.email_verified()?` | Check the current email's verification state |
| `ctx.request_password_reset(email)?` | Request a password recovery code |
| `ctx.reset_password(code, password)?` | Redeem a code while signed out and revoke existing sessions |

Session changes and mail requests belong in actions. See [authentication](/docs/authentication.md) for the complete flow.

## Forms and responses

Use [field validation](/docs/handlers.md#field-validation) with `form.validate` and `form.errors.name`. Read a single optional value with `form.get("name")?` or all checkbox values with `form.all("channel")`.

Use `form.parse::<Input>()?` with a Rust type deriving `serde::Deserialize`. The template sees loader output as `data`, validation feedback as `form.error` and success feedback as `form.success`. The compiler supplies the CSRF field for action forms.

- Return `Err(invalid("Check the title."))` from an action for a 422 validation error.
- Set `ctx.success("Saved.")` for one-time feedback.
- Return `ctx.redirect("/projects")` to [choose the next page](/docs/handlers.md#redirect-after-an-action).

## Shared Rust code

Declare shared models, input structs and helpers in `app/lib.rs`. Expose the items you need with `pub` and import them in `server.rs` or `api.rs` through `use crate::app;`. Keep access checks in shared helpers when several routes operate on the same records.
