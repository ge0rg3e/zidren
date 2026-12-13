# Rust handlers and SQLite

A route can pair `page.zidren` with `server.rs`. For an existing page, use `zidren make server /` or substitute its route. Zidren compiles the Rust module on the server. No database access code ships to the browser.

## Read and write data

Put this in `database/migrations/001_notes.sql` before the first run.

```sql
CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    body TEXT NOT NULL
);
```

This small example is a shared notebook. Anyone who can reach the app can read and add notes. For private records, use the [Studio handlers](../examples/studio/app/routes/server.rs), which check ownership on every task operation.

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

#[derive(Deserialize)]
struct Note {
    body: String,
}

pub fn load(ctx: &Context) -> Result<Data> {
    let mut query = ctx.db.prepare("SELECT body FROM notes ORDER BY id DESC LIMIT 50")?;
    let notes = query.query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(json!({ "notes": notes }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "add" {
        return Err(Error::Forbidden);
    }
    let note: Note = form.parse()?;
    let body = note.body.trim();
    if !(1..=200).contains(&body.chars().count()) {
        return Err(invalid("Enter 1 to 200 characters."));
    }
    ctx.db.execute("INSERT INTO notes(body) VALUES (?1)", [body])?;
    Ok(())
}
```

In the neighboring `page.zidren` file, display the loader output and submit the action.

```svelte
<form action={actions.add}>
  <label>Note <input name="body" maxlength="200" required /></label>
  <button>Add</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
<ul>{#each data.notes as note}<li>{note}</li>{/each}</ul>
```

The compiler supplies POST, an action name and a session-bound CSRF token. URL-encoded POST bodies are limited to 64 KiB. Each field name can occur once. Return `Ok(())` to stay on the page, `invalid(...)` for a 422 validation response or `Error::Forbidden` for a 403. A read-only route can omit `action`.

Action forms submit in place when JavaScript is available. The framework sends a single POST and patches the current page with the updated loader output, including validation errors. The compiled browser runtime preserves local state and resets it when the session rotates. The submitted form resets on success if its fields have not changed during the request. You can style the pending state with `form[aria-busy=true]`. Without JavaScript, the browser uses the normal redirect flow.

Use `{#each data.tasks as task (task.id)}` to keep draft edits with their record when a server action reorders a list. A stable HTML `id` also helps the browser match existing elements. See [keyed lists](components.md#keyed-lists).

The loader returns JSON. Template fields resolve at render time. Supported values include strings, booleans, signed integers, objects and lists. Null becomes empty text. Use `ctx.params` for route parameters and `ctx.db` for parameterized SQLite queries. The built-in form parser deserializes the body into a Rust struct.

## Redirect after an action

Use `ctx.redirect` to choose where a successful action takes the user. For example, the Studio account page signs the user out and sends them back to the welcome screen.

```rust
ctx.logout()?;
ctx.success("You signed out.");
ctx.redirect("/")
```

Use a root-relative path such as `/projects/42?tab=members`. Percent-encode spaces and non-ASCII characters. External URLs, fragments, backslashes and dot segments produce a validation error. Returning a validation error after choosing a destination keeps the form on the current page.

Native forms receive a 303 response. With `navigation = true`, the runtime loads hybrid and client destinations in the current document. Server-only destinations and projects with native navigation use a full page load. The destination uses its own query string. A route with a Rust loader can display the one-time message with `{form.success}`.

Try **Account** then **Sign out** in a guest workspace. See the [Studio action](../examples/studio/app/routes/account/server.rs) and [welcome page](../examples/studio/app/routes/page.zidren).

## Sessions

The [Studio example](../examples/studio) uses `ctx.register`, `ctx.login`, `ctx.guest` and `ctx.logout`. `ctx.require_user()?` returns an authenticated identity. Scope every private query to that identity. Guest users are authenticated and can be distinguished with `ctx.is_guest()?`. Signing out of a guest workspace deletes the guest user and dependent records with cascading foreign keys. A new guest sign-in also removes expired guest accounts.

Passwords use Argon2id. Session tokens rotate at sign-in and sign-out. Login and registration share an eight-attempt limit per email address per five minutes. Studio also supports email verification and password recovery. MFA and OAuth are still planned.

## Email and recovery

In Studio, create an account, choose **Verify email** and request a code. In another terminal, run `zidren mail examples/studio` from the framework repository root. Inside an app or its subdirectories, `zidren mail` uses the nearest `zidren.toml`. Copy the last code for your address and operation into the form. To try password recovery, sign out and choose **Forgot password?**.

Local development on loopback writes test messages under the app's `.zidren/mail/`. These files contain plaintext codes. Keep the directory private and out of version control. The CLI shows the last 15 minutes. A subsequent delivery removes expired previews.

The [account handler](../examples/studio/app/routes/account/server.rs) uses `ctx.request_verification()` and `ctx.verify_email(code)` for a signed-in account. Call `ctx.email_verified()?` in any handler that requires verification. Studio allows unverified users to manage their own tasks.

Use `ctx.request_password_reset(email)` and `ctx.reset_password(code, password)` for recovery. Studio returns the same confirmation for registered and unknown addresses. Codes expire in 15 minutes. Issuing another code for the same purpose replaces the first. Resetting the password revokes all sessions and outstanding codes for the account. Use `ctx.success(message)` to show `{form.success}` after a successful action.

Production builds disable delivery by default. Configure `ZIDREN_SMTP_HOST`, `ZIDREN_SMTP_USER`, `ZIDREN_SMTP_PASSWORD` and `ZIDREN_MAIL_FROM` together for authenticated SMTP with implicit TLS on port 465. Use a bare sender address. A bounded in-memory queue decouples delivery from the request. Queued mail is lost on shutdown and failed deliveries are logged without retries. Add upstream request limits and monitor delivery failures before deployment.

## Operations

- Development applies migrations at startup. The default database lives at `.zidren/app.sqlite3`, outside the generated build and dev workspaces. Treat the database as persistent data.
- Use numbered SQL files in `database/migrations`. Zidren applies them in filename order, records checksums and rejects changes to applied files. Add a new migration to change a deployed schema. Back up the database before applying changes.
- The standalone server uses `HOST` and `PORT`. The default host is loopback. Keep development local. For a full-stack deployment behind a trusted HTTPS proxy, configure TLS termination and set `ZIDREN_HTTPS=1` for secure, host-only cookies. This environment setting does not configure TLS.
- Run the production executable with `migrate` before starting it on a new database or deploying new migrations. Set the same absolute `ZIDREN_DB` path in both commands. The app needs write access to the database directory.
- Treat templates, Rust handlers and migration SQL as trusted application source. Never expose the development server or build untrusted projects.
