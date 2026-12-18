# JSON API routes

Run `zidren make api api/projects/[id]` in a project. Zidren creates `app/routes/api/projects/[id]/api.rs`. Start or restart `zidren dev`, then open `/api/projects/42`. The generated public GET handler returns `{"ok":true,"params":{"id":"42"}}`.

The generated handler uses `&HttpContext` and runs without a database in a new project. Use [the cache API](/docs/cache.md#cache-api) to share expiring values across requests. The database examples below use `&Context` and SQL migrations.

The route argument is the entire URL path. Use any prefix. Pages and APIs share route matching, so a static path wins over a parameter and two handlers cannot claim the same route pattern. API-only apps can omit pages. Run `zidren check` to see the registered paths and compile their Rust functions.

Use `let project = http("api/projects/42").get()` in a component to load the example route. See [the HTTP client](/docs/requests.md#http-client) for all five methods and [external APIs](/docs/requests.md#external-apis) for cross-origin requests. To check permissions before dispatch, add [middleware](/docs/middleware.md).

For Stripe callbacks, use a [signed webhook handler](/docs/payments/stripe.md#signed-webhooks) in its own API route. Zidren verifies the original request body before dispatch.

## Session and cache behavior

A native HTTP-only application can use `HttpContext` without a database. In a database build, `HttpContext` aliases `Context`. Both types use the same session handling in that build. See [automatic state selection](/docs/cache.md#automatic-selection).

Zidren sends the CSRF token in the `x-zidren-csrf` response header on a successful native JSON GET. A same-origin client can use that token for writes in the same session. Obtain a fresh token after a sign-in or sign-out. Keep session responses private. The [generated Vercel adapter](/docs/serverless.md#rust-api) uses a separate stateless request context.

## Query a model

Create the table and model from [Zidren ORM](/docs/orm.md). Save this handler in `app/routes/api/books/api.rs`. Restart the dev server and visit `/api/books?available=true`.

```rust
use crate::app::Book;
use zidren_actions::{Context, Data, Result, invalid, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let books = ctx.orm.model::<Book>();
    let rows = match ctx.query.get("available") {
        None => books.all()?,
        Some("true") => books.filter("available", true).all()?,
        Some("false") => books.filter("available", false).all()?,
        _ => return Err(invalid("Use available=true or available=false.")),
    };
    Ok(json!({"driver": ctx.orm.driver(), "books": rows}))
}
```

## Write typed JSON

This public example uses the notes table from [Handlers and forms](/docs/handlers.md). Anyone with access to the app can count and add notes. For private data, call `ctx.require_user()?` and scope each query to the user's ID as in Studio.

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

## Methods and signatures

Define only the methods the route supports. For `get` and `call`, return `Result<T>` with a serializable Rust type such as `Vec<Person>` or `Data`. See [request checks](/docs/requests.md#check-requests-before-running) for field completion and validation. Other methods return `Result<Data>`. Use `ctx.params` for path parameters and `ctx.query.get("status")` for query values. Share Rust helpers between handlers by defining them in `app/lib.rs` and importing them with `use crate::app;`.

| Rust function | HTTP method | Success |
| --- | --- | --- |
| `get(&Context)` | GET or HEAD | 200, no body for HEAD |
| `call(&Context, ...)` | POST with named arguments, instead of `post` | 201 |
| `post(&Context, T)` | POST | 201 |
| `put(&Context, T)` | PUT | 200 |
| `patch(&Context, T)` | PATCH | 200 |
| `delete(&Context)` | DELETE | 200 |

## Realtime endpoints

Each `api.rs` can define one GET handler. Choose `get` for JSON, [`websocket`](/docs/realtime.md#websocket-handler) for two-way text messages, [`sse`](/docs/realtime.md#sse-handler) for a one-way feed or [`stream`](/docs/realtime.md#streaming-html) for progressive HTML. The WebSocket handler returns `Result<Socket>`. Both streaming handlers return `Result<Stream>`.

## OpenAPI and Swagger UI

Set `openapi = true` at the top level of `zidren.toml` and restart the server. Visit `/openapi.json` for the OpenAPI 3.1 document and `/swagger` for Swagger UI. This exposes the route inventory. Swagger UI loads its assets from jsDelivr. The generator reads public handlers from `api.rs`, including named `call` arguments and bracket path parameters. Dynamic JSON and unsupported Rust types use open schemas. Existing authentication and CSRF requirements still apply to actual requests.

## Sessions and CSRF

For writes, send the session cookie and the `X-Zidren-CSRF` header from a successful API GET in the same session. Refresh both after sign-in or sign-out. For POST, PUT and PATCH, send `Content-Type: application/json` and a JSON body matching the public Rust type `T` derived with `Deserialize`. The request limit is 64 KiB.

## Send a request

With the public notes endpoint running on port 3000, use `curl` to save the session cookie and read the CSRF token. Send both with the POST request.

```sh
url="http://127.0.0.1:3000/api/notes"
jar=$(mktemp)
csrf=$(curl -fsS -c "$jar" -D - -o /dev/null "$url" |
  awk 'tolower($1) == "x-zidren-csrf:" { sub(/\r$/, "", $2); print $2 }')
curl -fsS -b "$jar" -H "X-Zidren-CSRF: $csrf" \
  -H "Content-Type: application/json" \
  -d '{"body":"First note"}' "$url"
rm -f "$jar"
```

The POST returns status 201 and the saved record. Send a blank body field to trigger validation. The Studio endpoints below additionally require a signed-in session.

## Error responses

Most handler errors use `{"error":"..."}`. `Error::Fields` returns 422 with an `errors` object. `Error::RateLimited` returns 429. Return `invalid(message)` for 422, `Error::Forbidden` for 403 or `Error::NotFound` for 404. The framework returns 400 for malformed JSON, 405 for unsupported methods, 413 for oversized requests and 415 for an unsupported content type. Internal errors return a generic 500 response.

## Try the Studio API

Start [Studio](/docs/sessions.md) and choose **Try the live demo**. In a second tab on the same origin, open `/api/tasks?status=open`. Change a task in the first tab and reload the JSON tab to see the result. Each session sees only its own account's tasks.

| Request | Body or filter |
| --- | --- |
| `GET /api/tasks` | Optional `status=open`, `done` or `all` |
| `POST /api/tasks` | `{"title":"Publish notes","category":"Product"}` |
| `GET /api/tasks/42` | Use an ID from the list |
| `PUT /api/tasks/42` | `{"title":"Review notes","category":"Design","done":false}` |
| `PATCH /api/tasks/42` | `{"done":true}` |
| `DELETE /api/tasks/42` | No body. Returns the deleted task. |
