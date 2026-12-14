# Rust handlers and databases

Generated `HttpContext` handlers support APIs, forms, [cache and background jobs](cache.md) without a database. The examples below add SQL.

Use [Zidren ORM](orm.md) through `ctx.orm` for models backed by SQLite, PostgreSQL, MySQL or MariaDB. The examples below use the local SQLite connection `ctx.db`, which stores accounts and sessions by default. See [unified storage](orm.md#unified-storage) for remote authentication and [Launch](launch.md) for middleware, typed Rust calls and field validation.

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

The compiler supplies POST, an action name and a session-bound CSRF token. URL-encoded POST bodies are limited to 64 KiB. For [file uploads](storage.md#upload-a-file), declare a separate multipart action. For checkbox groups or multiple selects, read repeated values with `form.all`. Reserved fields and built-in auth actions still require single values. Return `Ok(())` to stay on the page, `invalid(...)` for a 422 validation response or `Error::Forbidden` for a 403. A read-only route can omit `action`.

Action forms submit in place when JavaScript is available. The framework sends a single POST and patches the current page with the updated loader output, including validation errors. The compiled browser runtime preserves local state and resets it when the session rotates. The submitted form resets on success if its fields have not changed during the request. You can style the pending state with `form[aria-busy=true]`. Without JavaScript, the browser uses the normal redirect flow.

Use `{#each data.tasks as task (task.id)}` to keep draft edits with their record when a server action reorders a list. A stable HTML `id` also helps the browser match existing elements. See [keyed lists](components.md#keyed-lists).

The loader returns JSON. Template fields resolve at render time. Supported values include strings, booleans, signed integers, objects and lists. Null becomes empty text. Use `ctx.params` for route parameters and `ctx.db` for parameterized SQLite queries. The built-in form parser deserializes the body into a Rust struct.

## Field validation

Place these files in `app/routes/brief/`. Use the same name for all the channel checkboxes. An unchecked checkbox contributes no value. Server validation also runs for native form submissions.

**Client**

```zidren
<form action={actions.review}>
  <label>Project <input name="project" /></label>
  <small role="alert">{form.errors.project}</small>
  <fieldset>
    <legend>Channels</legend>
    <label><input type="checkbox" name="channel" value="Web" />Web</label>
    <label><input type="checkbox" name="channel" value="Mobile" />Mobile</label>
  </fieldset>
  <small role="alert">{form.errors.channel}</small>
  <button>Review</button>
  <output>{form.success}</output>
</form>
```

**Server**

```rust
use zidren_actions::{Context, Data, Error, Form, Result, Rule, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "review" {
        return Err(Error::Forbidden);
    }
    form.validate(&[
        ("project", Rule::Required),
        ("project", Rule::Count(1, 1)),
        ("project", Rule::Max(40)),
        ("channel", Rule::Count(1, 2)),
        ("channel", Rule::OneOf(&["Web", "Mobile"])),
    ])?;
    let project = form.get("project")?.unwrap_or_default().trim();
    ctx.success(format!("{project} · {}", form.all("channel").join(" + ")));
    Ok(())
}
```

Save the Client block as `page.zidren` and the Server block as `server.rs`. Restart development and open `/brief`. Submit the empty form to see both errors. Enter **Launch**, check both boxes and submit again to see **Launch · Web + Mobile**.

| Rule | What it checks |
| --- | --- |
| `Required` | At least one submitted value and no blank values after trimming |
| `Min(n)`, `Max(n)` | Character length of each submitted string, including whitespace |
| `Integer(low, high)` | Each value parses as an integer in the inclusive range |
| `OneOf(&["Web", "Mobile"])` | Every submitted value belongs to the allowed set |
| `Matches("password")` | The ordered values equal those of the named field |
| `Count(low, high)` | Number of submitted values, including duplicates, within the inclusive range |

Rules run in declaration order. `validate` returns `Error::Fields` with the first error per failing field. The page receives HTTP 422, a general `form.error` and individual `form.errors.name` strings. A field without an error renders an empty string. Pair per-value checks with `Required` or `Count` when a field must be present. Validate uniqueness separately if duplicates matter.

`form.all("channel")` returns a slice in submission order, empty when absent. `form.get("project")?` returns an optional string slice and rejects repeated values. `form.parse::<Input>()?` rejects repeated names anywhere in the form. Repeated `_csrf`, `_action` or built-in auth fields cause HTTP 400 before the handler runs.

## JSON API routes

Run `zidren make api api/projects/[id]` in a project. Zidren creates `app/routes/api/projects/[id]/api.rs`. Start or restart `zidren dev`, then open `/api/projects/42`. The generated public GET handler returns `{"ok":true,"params":{"id":"42"}}`.

The route argument is the entire URL path. Use any prefix. Pages and APIs share route matching, so a static path wins over a parameter and two handlers cannot claim the same route pattern. API-only apps can omit pages. Run `zidren check` to see the registered paths and compile their Rust functions.

This public example uses the shared notebook table above. Anyone with access to the app can count and add notes. For private data, call `ctx.require_user()?` and scope each query to the user's ID as in Studio.

```rust
// app/routes/api/notes/api.rs
use serde::Deserialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Deserialize)]
pub struct Note {
    body: String,
}

pub fn get(ctx: &Context) -> Result<Data> {
    let count: i64 = ctx.db.query_row("SELECT count(*) FROM notes", [], |row| row.get(0))?;
    Ok(json!({"count": count}))
}

pub fn post(ctx: &Context, input: Note) -> Result<Data> {
    let body = input.body.trim();
    if !(1..=200).contains(&body.chars().count()) {
        return Err(invalid("Enter 1 to 200 characters."));
    }
    ctx.db.execute("INSERT INTO notes(body) VALUES (?1)", [body])?;
    Ok(json!({"id": ctx.db.last_insert_rowid(), "body": body}))
}
```

Define only the methods the route supports. For `get` and `call`, return `Result<T>` with a serializable Rust type such as `Vec<Person>` or `Data`. See [request checks](requests.md#check-requests-before-running) for field completion and validation. Other methods return `Result<Data>`. Use `ctx.params` for path parameters and `ctx.query.get("status")` for query values. Share Rust helpers between handlers by defining them in `app/lib.rs` and importing them with `use crate::app;`.

| Rust function | HTTP method | Success |
| --- | --- | --- |
| `get(&Context)` | GET or HEAD | 200, no body for HEAD |
| `call(&Context, ...)` | POST with named arguments, instead of `post` | 201 |
| `post(&Context, T)` | POST | 201 |
| `put(&Context, T)` | PUT | 200 |
| `patch(&Context, T)` | PATCH | 200 |
| `delete(&Context)` | DELETE | 200 |

For writes, send the session cookie and the `X-Zidren-CSRF` header from a successful API GET in the same session. Refresh both after sign-in or sign-out. For POST, PUT and PATCH, send `Content-Type: application/json` and a JSON body matching the public Rust type `T` derived with `Deserialize`. The request limit is 64 KiB.

Most handler errors use `{"error":"..."}`. `Error::Fields` returns 422 with an `errors` object. `Error::RateLimited` returns 429. Return `invalid(message)` for 422, `Error::Forbidden` for 403 or `Error::NotFound` for 404. The framework returns 400 for malformed JSON, 405 for unsupported methods, 413 for oversized requests and 415 for an unsupported content type. Internal errors return a generic 500 response.

### Try the Studio API

Choose **Try the live demo** in Studio. In a second tab on the same origin, open `/api/tasks?status=open`. Change a task in the first tab and reload the JSON tab to see the result. Each session sees only its own account's tasks.

| Request | Body or filter |
| --- | --- |
| `GET /api/tasks` | Optional `status=open`, `done` or `all` |
| `POST /api/tasks` | `{"title":"Publish notes","category":"Product"}` |
| `GET /api/tasks/42` | Use an ID from the list |
| `PUT /api/tasks/42` | `{"title":"Review notes","category":"Design","done":false}` |
| `PATCH /api/tasks/42` | `{"done":true}` |
| `DELETE /api/tasks/42` | No body. Returns the deleted task. |

See the [collection](../examples/studio/app/routes/api/tasks/api.rs), [individual task](../examples/studio/app/routes/api/tasks/%5Bid%5D/api.rs) and [shared helpers](../examples/studio/app/lib.rs).

## Redirect after an action

Use `ctx.redirect` to choose where a successful action takes the user. For example, the Studio account page signs the user out and sends them back to the welcome screen.

```rust
ctx.logout()?;
ctx.success("You signed out.");
ctx.redirect("/")
```

Use a root-relative path such as `/projects/42?tab=members`. Percent-encode spaces and non-ASCII characters. External URLs, fragments, backslashes and dot segments produce a validation error. Returning a validation error after choosing a destination keeps the form on the current page.

Native forms receive a 303 response. By default, the runtime loads hybrid and client destinations in the current document. Server-only destinations and projects with native navigation use a full page load. The destination uses its own query string. A route with a Rust loader can display the one-time message with `{form.success}`.

Try **Account** then **Sign out** in a guest workspace. See the [Studio action](../examples/studio/app/routes/account/server.rs) and [welcome page](../examples/studio/app/routes/page.zidren).

## Sessions

The [Studio example](../examples/studio) reads the session with `ctx.auth().get_session()?` and uses `ctx.auth_mut()` for email sign-in, registration and sign-out. `ctx.require_user()?` returns an authenticated identity. Scope every private query to that identity. Guest users are authenticated and can be distinguished with `ctx.is_guest()?`. Signing out of a guest workspace deletes the guest user and dependent records with cascading foreign keys. A new guest sign-in also removes expired guest accounts.

Passwords use Argon2id. Session tokens rotate at sign-in and sign-out. Login and registration share an eight-attempt limit per email address per five minutes. Studio also supports email verification and password recovery. See [authentication](auth.md) for built-in `.zidren` forms, social providers and custom issuers.

## Email and recovery

In Studio, create an account, choose **Verify email** and request a code. In another terminal, run `zidren mail examples/studio` from the framework repository root. Inside an app or its subdirectories, `zidren mail` uses the nearest `zidren.toml`. Copy the last code for your address and operation into the form. To try password recovery, sign out and choose **Forgot password?**.

Local development on loopback writes test messages under the app's `.zidren/mail/`. These files contain plaintext codes. Keep the directory private and out of version control. The CLI shows the last 15 minutes. A subsequent delivery removes expired previews.

The [account handler](../examples/studio/app/routes/account/server.rs) uses `ctx.request_verification()` and `ctx.verify_email(code)` for a signed-in account. Call `ctx.email_verified()?` in any handler that requires verification. Studio allows unverified users to manage their own tasks.

Use `ctx.request_password_reset(email)` and `ctx.reset_password(code, password)` for recovery. Studio returns the same confirmation for registered and unknown addresses. Codes expire in 15 minutes. Issuing another code for the same purpose replaces the first. Resetting the password revokes all sessions and outstanding codes for the account. Use `ctx.success(message)` to show `{form.success}` after a successful action.

See [Mail](mail.md) for custom templates, local previews, STARTTLS and sending application emails from jobs.

Production builds disable delivery by default. Configure `ZIDREN_SMTP_HOST`, `ZIDREN_SMTP_USER`, `ZIDREN_SMTP_PASSWORD` and `ZIDREN_MAIL_FROM` together for authenticated SMTP with implicit TLS on port 465. Use a bare sender address. For account emails, a bounded in-memory queue decouples delivery from the request. Queued mail is lost on shutdown and failed deliveries are logged without retries. Add upstream request limits and monitor delivery failures before deployment.

## Operations

- Development applies local SQLite migrations at startup. Run `zidren db migrate` explicitly for remote ORM migrations. The default database lives at `.zidren/app.sqlite3`, outside the generated build and dev workspaces. Treat the database as persistent data.
- Use numbered SQL files in `database/migrations`. Zidren applies them in filename order, records checksums and rejects changes to applied files. Add a new migration to change a deployed schema. Back up the database before applying changes.
- The standalone server uses `HOST` and `PORT`. The default host is loopback. Keep development local. For a full-stack deployment behind a trusted HTTPS proxy, configure TLS termination and set `ZIDREN_HTTPS=1` for secure, host-only cookies. This environment setting does not configure TLS.
- Run the production executable with `migrate` before starting it on a new database or deploying new migrations. Use the same storage settings in both commands. For local storage set an absolute `ZIDREN_DB` path in a writable directory. For unified storage set both `ZIDREN_AUTH_STORAGE=orm` and `ZIDREN_DATABASE_URL`.
- Treat templates, Rust handlers and migration SQL as trusted application source. Never expose the development server or build untrusted projects.
