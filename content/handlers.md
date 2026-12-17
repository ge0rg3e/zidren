# Handlers and forms

A route can pair `page.zidren` with `server.rs`. For an existing page, use `zidren make server /` or substitute its route. Zidren compiles the Rust module on the server. No database access code ships to the browser.

The generated `HttpContext` handler can process forms, set notices and use [cache and jobs](/docs/cache.md) without a database. The example below adds SQLite for persistent notes.

## Create a table

Put this in `database/migrations/001_notes.sql` before the first run.

```sql
CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    body TEXT NOT NULL
);
```

This small example is a shared notebook. Anyone who can reach the app can read and add notes. For private records, use the [Studio handlers](https://github.com/zidren-lab/zidren/tree/main/examples/studio/app/routes/server.rs), which check ownership on every task operation.

## Load and save notes

Save the following as `app/routes/notes/server.rs`.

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

## Submit a form

In the neighboring `page.zidren` file, display the loader output and submit the action.

```zidren
<form action={actions.add}>
  <label>Note <input name="body" maxlength="200" required /></label>
  <button>Add</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
<ul>{#each data.notes as note}<li>{note}</li>{/each}</ul>
```

The compiler supplies POST, an action name and a session-bound CSRF token. URL-encoded POST bodies are limited to 64 KiB. For [file uploads](/docs/storage.md#upload-a-file), declare a separate multipart action. Use `form.all` for repeated fields. Reserved fields and built-in auth actions still require single values. Return `Ok(())` to stay on the page, `invalid(...)` for a 422 validation response or `Error::Forbidden` for a 403. A read-only route can omit `action`.

Restart `zidren dev`, open `/notes`, and add a note. Submit a space to test validation.

## Action lifecycle

Action forms submit in place when JavaScript is available. The framework sends a single POST and patches the current page with the updated loader output, including validation errors. The compiled browser runtime preserves local state and resets it when the session rotates. The submitted form resets on success if its fields have not changed during the request. You can style the pending state with `form[aria-busy=true]`. Without JavaScript, the browser uses the normal redirect flow.

For lists that can move, [key each row](/docs/state.md) with a stable record ID. A stable HTML `id` can also help match existing elements.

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

## Declarative validation

In a page's `server.rs`, export `rules` alongside the existing `load` and `action` functions. Zidren validates the submitted values before dispatching the action.

```rust
use zidren_actions::Rule;

pub fn rules(name: &str) -> Vec<(&'static str, Rule<'static>)> {
    match name {
        "signup" => vec![("email", Rule::Required), ("email", Rule::Email)],
        _ => vec![],
    }
}
```

Render `{form.errors.email}` next to the input. The first failure for each field produces a 422 response. Use `Rule::Url` for an absolute HTTP or HTTPS address. Combine format checks with `Rule::Required` to reject empty input.

For the `signup` action, name the input `email` and submit the form to `{actions.signup}`. Keep database checks such as email uniqueness in your action.

## Redirect after an action

Use `ctx.redirect` to choose where a successful action takes the user. For example, the Studio account page signs the user out and sends them back to the welcome screen.

```rust
ctx.logout()?;
ctx.success("You signed out.");
ctx.redirect("/")
```

Use a root-relative path such as `/projects/42?tab=members`. Percent-encode spaces and non-ASCII characters. External URLs, fragments, backslashes and dot segments produce a validation error. Returning a validation error after choosing a destination keeps the form on the current page.

Native forms receive a 303 response. By default, the runtime loads hybrid and client destinations in the current document. Server-only destinations and projects with native navigation use a full page load. The destination uses its own query string. A route with a Rust loader can display the one-time message with `{form.success}`.

Try **Account** then **Sign out** in a guest workspace.
