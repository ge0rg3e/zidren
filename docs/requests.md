# Requests and server functions

Call a JSON API with `http("api").get()`. The path resolves to `/api` even on nested pages. For automatic loading and caching, use `resource()`. For a Rust function with checked arguments, use `server()`. All three work in hybrid and client pages.

## HTTP client

For a single endpoint, put the URL in `http()` and the method after it.

```zidren
<script>
  let users = http("api").get()
</script>

{#await users}
  <p>Loading...</p>
{:then rows}
  {#each rows as user}
    <p>{user.name}</p>
  {:else}
    <p>No users yet.</p>
  {/each}
{:catch problem}
  <p role="alert">{problem.status} {problem.message}</p>
{/await}
```

This example expects `GET /api` to return a JSON array such as `[{"name":"Ada"}]`. In Launch, change the URL to `"api/people"` to try it against the directory endpoint.

## Try all five methods

Run `zidren dev` in `examples/launch` and open [the HTTP playground](http://127.0.0.1:3015/http). Try all five methods, then clear the title and click **PATCH** to see a validation error. The endpoint previews changes without saving them.

To run this example in your own project, put the client in `app/routes/page.zidren` and the server in `app/routes/api/preview/api.rs`. Restart `zidren dev` after adding the Rust handler.

**Client**

```zidren
<script>
  let api = http("api/preview").get()
  let mut title = "A new release"
</script>

<input bind:value={title} />
<button onclick={() => api.get()}>Read</button>
<button onclick={() => api.post({ title })}>Create</button>
<button onclick={() => api.put({ title })}>Replace</button>
<button onclick={() => api.patch({ title })}>Update</button>
<button onclick={() => api.delete()}>Delete</button>

{#await api}
  <p>Sending...</p>
{:then result}
  <p>{api.status} {result.title}</p>
{:catch error}
  <p role="alert">{error.status} {error.message}</p>
{/await}
```

**Server**

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Deserialize)]
pub struct Draft {
    title: String,
}

fn preview(method: &str, draft: Draft) -> Result<Data> {
    let title = draft.title.trim();
    if title.is_empty() || title.chars().count() > 80 {
        return Err(invalid("Enter a title with 1 to 80 characters."));
    }
    Ok(json!({ "method": method, "title": title }))
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "GET", "title": "Launch day" }))
}

pub fn post(_: &Context, draft: Draft) -> Result<Data> {
    preview("POST", draft)
}

pub fn put(_: &Context, draft: Draft) -> Result<Data> {
    preview("PUT", draft)
}

pub fn patch(_: &Context, draft: Draft) -> Result<Data> {
    preview("PATCH", draft)
}

pub fn delete(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "DELETE", "title": "Draft removed" }))
}
```

The declaration above sends one GET when the component mounts. The **Read** button repeats it. To wait for a click, declare `let api = http("api/preview")` without `.get()`. Only GET runs automatically. Put writes in event handlers.

Each call updates `api.loading`, `api.data`, `api.status` and `api.error`. A new request cancels a pending GET. A pending write ignores further calls on that client. Use separate clients for independent requests.

## Direct calls and base URLs

When you do not need to display the response, call a method directly in a handler.

```zidren
<script>
  let title = "Launch day"
  fn save() { http("api/preview").post({ title }) }
</script>

<button onclick={save}>Save</button>
<button onclick={() => http("/api/preview").delete()}>Delete</button>
```

For multiple endpoints, choose a base URL such as `let api = http("/api")` and call `api.get("/people")`. With `let api = http()` supply a local path starting with `/` or an absolute HTTPS URL to each method. Omit the URL argument when you already supplied the full endpoint to `http`.

| Method | Behavior |
| --- | --- |
| `api.get(url, options)` | Read JSON |
| `api.post(url, body, options)` | Send a new JSON object |
| `api.put(url, body, options)` | Replace a record |
| `api.patch(url, body, options)` | Update selected fields |
| `api.delete(url, options)` | Delete without a request body |

Omit `options` for the defaults. A missing body defaults to `{}`. Write `{ title }` to send a binding under its own name or `{ name: title.trim(), published: true }` to compute fields. A 204 or 205 response succeeds with empty data. Other successful responses must contain JSON.

## External APIs

Use a fixed HTTPS base URL for a service. Replace the example origin with your own API. With `let api = http()` you can also pass a full URL directly, as in `api.get("https://api.example.com/posts")`.

```zidren
<script>
  let posts = http("https://api.example.com/v1")
  let id = 42
  let mut term = ""
  fn search() {
    posts.get("/posts", {
      params: { q: term, limit: 10 },
      headers: { "Accept": "application/json" },
      timeout: 5000
    })
  }
  fn publish() {
    posts.patch("/posts/{id}", { published: true }, { timeout: 5000 })
  }
</script>

<input type="search" bind:value={term} />
<button onclick={search}>Search</button>
<button onclick={publish}>Publish</button>
<p aria-live="polite">{posts.status} {posts.error}</p>
```

For a single external GET you can also declare `let posts = http("https://api.example.com/v1/posts").get()`.

| Option | Example | Behavior |
| --- | --- | --- |
| `params` | `{ q: term, tag: ["rust", "web"] }` | Appends encoded query parameters, repeating the key for each list item |
| `headers` | `{ "Accept": "application/json" }` | Adds request headers. Zidren manages Content-Type and its own CSRF headers |
| `timeout` | `5000` | Stops waiting for the API response after five seconds |

Zidren encodes each URL placeholder and query parameter. The timeout is a positive number of milliseconds for the API fetch. A network failure, timeout or blocked cross-origin response has status zero. Timing out does not undo a write already received by a server.

Relative URLs use the application's session and automatic CSRF protection for writes. Absolute URLs use browser CORS, omit cookies and send no automatic Zidren credentials or referrer. Redirects fail. HTTP is accepted for loopback development only. The external service must allow your origin, methods and headers. See [MDN on cross-origin requests](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#making_cross-origin_requests).

Template code and custom headers are visible to the browser. Keep private API keys in Rust. For services that require a secret or do not allow browser access, expose a dedicated local handler that calls a fixed upstream endpoint.

## Choose a request binding

| Task | Use |
| --- | --- |
| Render data in the initial response or without browser scripts | A [Rust loader](full-stack.md#read-and-write-data) and `data` |
| Load once when a component mounts | `http("api/people").get()` |
| Send JSON on a click | `http("api/preview").patch({ title })` in the handler |
| Repeat a GET when a search term changes and reuse cached results | `resource("/api/estimate", 60)` |
| Call Rust from a click handler and display its result | `server("/api/estimate")` and `.call(seats)` |
| Submit form fields, show errors or redirect | A [form action](full-stack.md#field-validation) |
| Define PUT, PATCH or DELETE endpoints | [JSON API routes](full-stack.md#json-api-routes) |

Declare `resource()` and `server()` bindings with `let`. Use a local application path starting with a single slash. Keep the path fixed for `server()`. A `resource()` URL can include declared bindings in braces. These two bindings reject external URLs, fragments and paths under `/_zidren/`. Use `http()` for external APIs.

## Request a quote

Create the two files below in a Zidren project. The Client example goes in `app/routes/page.zidren`. The Server example goes in `app/routes/api/estimate/api.rs`. Both requests use the same path. GET reads the unit price and POST computes the total.

**Client**

```zidren
<script>
  let mut seats = 3
  let price = resource("/api/estimate", 60)
  let quote = server("/api/estimate")
</script>

{#if price.loading}
  <p>Loading price…</p>
{:else if price.error != ""}
  <p role="alert">{price.error}</p>
{:else if price.status == 200}
  <p>{price.data.unit} USD per seat</p>
{/if}
<button onclick={() => price.refresh()}>Refresh price</button>

<label>Seats <input type="number" bind:value={seats} /></label>
<button disabled={quote.loading} onclick={() => quote.call(seats)}>Get quote</button>
{#if quote.loading}
  <p>Calculating…</p>
{:else if quote.error != ""}
  <p role="alert">{quote.error}</p>
{:else if quote.status == 201}
  <output>{quote.data.total} USD for {quote.data.seats} seats</output>
{/if}
```

**Server**

```rust
use serde::Serialize;
use zidren_actions::{Context, Data, Result, invalid, json};

const UNIT: i64 = 12;

#[derive(Serialize)]
pub struct Quote {
    seats: i64,
    total: i64,
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({ "unit": UNIT }))
}

pub fn call(_: &Context, seats: i64) -> Result<Quote> {
    if !(1..=100).contains(&seats) {
        return Err(invalid("Choose 1 to 100 seats."));
    }
    Ok(Quote { seats, total: seats * UNIT })
}
```

Run `zidren check` and start or restart `zidren dev`. Open the printed URL. The page loads **12 USD per seat**. Enter **8** and click **Get quote** to see **96 USD for 8 seats**. Enter **0** and try again to see the validation message. In the browser's Network panel, the first call also fetches a CSRF token.

## Read the response

| Field | Meaning |
| --- | --- |
| `.loading` | True while waiting. A resource starts loading on mount. A server function waits for a call. |
| `.status` | HTTP status, or zero before a response, after invalidation or on a network failure |
| `.data` | Parsed JSON on success. A pending refresh can still have the previous value. |
| `.error` | Empty on success. A failed request uses the JSON `error` string when available, otherwise `Request failed`. |

Check loading and error before displaying a result. Editing the input leaves the last successful quote on screen until the next call. Display `quote.data.seats` alongside the total so it always describes the submitted value. When the response contains an array or nested fields, use `{#await}`. An ordinary reactive `{#if}` prepares both branches up front, before an array is available.

## Live search

Run `zidren dev` in `examples/launch` and open [the team directory](http://127.0.0.1:3015/people). Search for **Engineering** to see two people. Clear the search to reuse the original result. To add the same feature to your own project, save the client as `app/routes/people/page.zidren` and the server as `app/routes/api/people/api.rs`.

**Client**

```zidren
<script>
  let mut search = ""
  let people = resource("/api/people?q={search}", {
    debounce: 250,
    cache: 60
  })
</script>

<main>
  <h1>Launch team</h1>
  <label>Search by name or team
    <input type="search" bind:value={search} placeholder="Try Engineering" />
  </label>
  <div aria-live="polite">
    {#await people}
      <p role="status">Searching...</p>
    {:then data}
      {#each data as person (person.id)}
        <article><strong>{person.name}</strong><span>{person.team}</span></article>
      {:else}
        <p>No matching people.</p>
      {/each}
    {:catch error}
      <p role="alert">{error.message}</p>
      <button onclick={() => people.refresh()}>Retry</button>
    {/await}
  </div>
</main>
```

**Server**

```rust
use serde::Serialize;
use zidren_actions::{Context, Result, invalid};

#[derive(Serialize)]
pub struct Person {
    id: i64,
    name: &'static str,
    team: &'static str,
}

pub fn get(ctx: &Context) -> Result<Vec<Person>> {
    let query = ctx.query.get("q").unwrap_or_default().trim().to_lowercase();
    if query.chars().count() > 40 {
        return Err(invalid("Use up to 40 characters."));
    }
    let people = [
        (1, "Ada Kim", "Design"),
        (2, "Leon Rossi", "Engineering"),
        (3, "Mira Chen", "Marketing"),
        (4, "Noah Silva", "Engineering"),
    ];
    Ok(people
        .into_iter()
        .filter(|(_, name, team)| {
            name.to_lowercase().contains(&query) || team.to_lowercase().contains(&query)
        })
        .map(|(id, name, team)| Person { id, name, team })
        .collect())
}
```

The first GET starts on mount. Changing `search` cancels any older request immediately. For an uncached URL, the new GET starts after 250 milliseconds without further edits. A failed request shows the server message. **Retry** bypasses both the cache and the delay. Type more than 40 characters to try the validation error.

| Option | Unit | Default |
| --- | --- | --- |
| `debounce` | Milliseconds after the last parameter change | `0` |
| `cache` | Seconds to keep a successful result for a resolved URL | `0` |

The shorthand `resource("/api/people", 60)` sets only the cache duration. Use a declared string, integer or boolean for each placeholder. Zidren encodes values separately, so a search like `a & b` stays in one query parameter. For transformations declare `let term = derived(search.trim())` and interpolate `{term}`. Keep the first path segment fixed. Later segments can use bindings, as in `/api/projects/{id}`. Empty path values, slashes in path values and dot segments are rejected.

## Await a response

Use `{#await people}` for pending content, `{:then rows}` for the decoded JSON and an optional `{:catch error}` for failures. The names belong to their own branches. Only the active branch mounts. For an object containing an array, iterate `{#each result.items as row (row.id)}` in the success branch. An empty array is a successful response and uses `{:else}` inside the loop.

The error exposes `error.message` and `error.status`. Network failures have status zero. You can also await a `server()` binding. It renders no branch until you call it. After `invalidate()` a resource stays idle until you load it or change a parameter. Use hybrid or client rendering for interactive requests. For server-only pages use a loader.

## Render a list on first load

For a list of records, use the page loader. In a separate route, put the first block in `app/routes/people/page.zidren` and the second in `app/routes/people/server.rs`. Restart the dev server and open `/people`. The loader returns an array even when no records match.

**Client**

```zidren
<ul>
  {#each data.items as user (user.id)}
    <li>{user.name}</li>
  {:else}
    <li>No users yet.</li>
  {/each}
</ul>
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({ "items": [
        { "id": 1, "name": "Ada" },
        { "id": 2, "name": "Lin" }
    ] }))
}
```

## Cache and invalidation

For the second argument to `resource`, pass either a cache duration in seconds or an options object with `cache`, `debounce` and `poll`. All three options are off by default. The mounted page caches up to 64 resolved URLs, including their query strings. Inserting a new entry at capacity evicts the oldest entry. A page remount, including an enhanced form response, starts a new cache.

| Operation | Behavior |
| --- | --- |
| `price.load()` | Reuse a fresh cached response or request the URL again |
| `price.refresh()` | Evict the cached entry and start a fresh GET |
| `price.invalidate()` | Cancel the binding's pending request, evict its cache entry and clear its result without fetching |

A newer read on the same binding cancels the previous one. A successful server call clears the page cache. Displayed resources keep their current data until you reload or invalidate them. A second call on the same server binding is ignored while its POST is pending. Leaving the page cancels browser requests. A server operation that has already started can still finish.

## Poll for updates

Use `let jobs = resource("/api/jobs", { poll: 1000 })` for a status endpoint. The interval is in milliseconds, from 1000 to 2147483647. The first GET runs on mount. A poll bypasses the local cache and keeps the previous response visible during the request. Zidren skips ticks during pending requests or while the document is hidden, checks again on return and stops the timer when leaving the page.

## Match Rust arguments

`quote.call(seats)` sends `{"seats":8}` when the binding contains the integer 8. For `pub fn call(ctx: &Context, seats: i64, currency: String)`, use `quote.call(seats, currency)` with both bindings declared. Use local names once each. Assign expressions to a binding first. For a handler taking only the context, use `.call()`.

Arguments travel by name. Both `quote.call(currency, seats)` and `quote.call(seats, currency)` send the same keys. Define either `call` or `post` in one `api.rs`. Both handle POST.

## Check requests before running

Run `zidren check` after editing a Rust handler. The compiler reads the local `api.rs` files and checks your templates before invoking Cargo. The same checks run in `zidren build`, in development and in the editor.

Try these edits one at a time in the examples above.

| Change | Diagnostic |
| --- | --- |
| Replace `quote.call(seats)` with `quote.call()` | Expected `quote.call(seats)` |
| Initialize `seats` with `"3"` | Expected an integer, found a string |
| Write `quote.data.totla` | Unknown field. Available fields are `seats` and `total` |
| Write `person.department` in the search results | Unknown field. Available fields are `id`, `name` and `team` |

For `server()`, Zidren checks the names of all arguments and infers strings, booleans, integers, numbers and lists when possible. A project with local API routes also gets an error for a missing server route or a route without a POST handler.

For both `get` and `call`, return a struct that derives `Serialize` in the same `api.rs` or import a shared record with `use crate::app::models::Person` from `app/lib.rs`. Local modules, grouped imports, aliases and qualified paths work in both the editor and CLI. Zidren follows nested records and lists through `.data`, `{:then}` and `{#each}`. Use JSON field names in templates. For example, `#[serde(rename_all = "camelCase")]` exposes `grand_total` as `grandTotal`. Explicit `rename` and skipped fields are respected.

A query such as `?q={search}` keeps the GET response type. A URL like `/api/people/{id}` uses the response type of `/api/people/[id]` when it is the only matching pattern. A competing static path keeps the response dynamic. Field checks also stop at `Data`, external crates, glob imports and unsupported serialization rules. Ordinary `post` handlers validate their body at runtime.

The server still checks every submitted key and deserializes each value. Missing, extra or mistyped arguments return 422. A successful call returns 201. Keep range checks and permission checks in Rust.

## Sessions and errors

The browser sends the session cookie and automatically obtains the CSRF token for writes. Keep secrets in server code. The quote endpoint is public. For private data, check `ctx.require_user()?` and scope queries to that account. See [middleware](launch.md#intercept-requests) for route checks.

A 403 can mean a missing permission or an expired session. A 422 means the handler rejected the input. A 429 means the request limit was reached. Display the error and let the user retry when appropriate. For a runnable project with caching, shared state and validation, see [Launch](../examples/launch).
