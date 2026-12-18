# Requests and server functions

On hybrid and client pages, use `http()` for JSON, `resource()` for reactive reads and `server()` for typed Rust calls. For live feeds, see [realtime connections](/docs/realtime.md).

## HTTP client

Paths resolve from the site root. This endpoint returns an array such as `[{"name":"Ada"}]`.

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

## Try all five methods

Run `zidren dev` in `examples/launch`. The HTTP playground previews changes without saving. To use it elsewhere, save these files as `app/routes/page.zidren` and `app/routes/api/preview/api.rs`.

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

Only GET runs on mount. Omit `.get()` to wait for a click. A new call cancels an older GET. A pending write ignores further calls on that client.

## Direct calls and base URLs

Call a method directly when you don’t need response state.

```zidren
<script>
  let title = "Launch day"
  fn save() { http("api/preview").post({ title }) }
</script>

<button onclick={save}>Save</button>
<button onclick={() => http("/api/preview").delete()}>Delete</button>
```

Use `http("/api")` with `api.get("/people")`, or `http()` with a root-relative path or full HTTPS URL.

| Method | Behavior |
| --- | --- |
| `api.get(url, options)` | Read JSON |
| `api.post(url, body, options)` | Send a new JSON object |
| `api.put(url, body, options)` | Replace a record |
| `api.patch(url, body, options)` | Update selected fields |
| `api.delete(url, options)` | Delete without a request body |

Bodies default to `{}`. Responses must be JSON except for empty 204 or 205 responses.

## External APIs

Use HTTPS for external APIs. HTTP works only on loopback.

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

| Option | Example | Behavior |
| --- | --- | --- |
| `params` | `{ q: term, tag: ["rust", "web"] }` | Appends encoded query parameters, repeating the key for each list item |
| `headers` | `{ "Accept": "application/json" }` | Adds request headers. Zidren manages Content-Type and its own CSRF headers |
| `timeout` | `5000` | Stops waiting for the API response after five seconds |

Absolute URLs use browser CORS. Allow the origin, headers and methods on the upstream server. Zidren omits cookies, automatic CSRF tokens and referrers, and rejects redirects.

Keep secrets in a Rust handler that calls a fixed upstream URL. Network failures, timeouts and blocked requests report status zero. A timeout cannot undo a write.

## Choose a request binding

| Task | Use |
| --- | --- |
| Render data in the initial response or without browser scripts | A [Rust loader](/docs/handlers.md#load-and-save-notes) and `data` |
| Load once when a component mounts | `http("api/people").get()` |
| Send JSON on a click | `http("api/preview").patch({ title })` in the handler |
| Repeat a GET when a search term changes and reuse cached results | `resource("/api/estimate", 60)` |
| Call Rust from a click handler and display its result | `server("/api/estimate")` and `.call(seats)` |
| Submit form fields, show errors or redirect | A [form action](/docs/handlers.md#field-validation) |
| Define PUT, PATCH or DELETE endpoints | [JSON API routes](/docs/api.md) |

Declare `resource()` and `server()` with `let`. Use a single leading slash, no fragment and no `/_zidren/` prefix. Only resources allow URL placeholders.

## Request a quote

Save these examples in `app/routes/page.zidren` and `app/routes/api/estimate/api.rs`. GET reads the price. POST calculates the quote.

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

Run `zidren check` and restart `zidren dev`. Eight seats should cost 96 USD. Zero seats should fail validation.

## Read the response

| Field | Meaning |
| --- | --- |
| `.loading` | True while waiting. A resource starts loading on mount. A server function waits for a call. |
| `.status` | HTTP status, or zero before a response, after invalidation or on a network failure |
| `.data` | Parsed JSON on success. A pending refresh can still have the previous value. |
| `.error` | Empty on success. A failed request uses the JSON `error` string when available, otherwise `Request failed`. |

During refresh, show the submitted values with the previous result. Use `{#await}` for nested data or lists because reactive `{#if}` prepares both branches before data arrives.

## Live search

Save these files as `app/routes/people/page.zidren` and `app/routes/api/people/api.rs`.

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

Editing the search cancels the previous GET. Uncached searches wait 250 ms. **Retry** bypasses both delay and cache.

| Option | Unit | Default |
| --- | --- | --- |
| `debounce` | Milliseconds after the last parameter change | `0` |
| `cache` | Seconds to keep a successful result for a resolved URL | `0` |

Use string, integer or boolean bindings. Values are encoded separately. Keep the first path segment fixed. Later segments such as `/api/projects/{id}` reject empty values, slashes and dot segments.

## Await a response

Use `{:then}` for the result and `{:catch}` for `error.message` and `error.status`. A server binding stays idle until called. For server-only pages, fetch data in a loader.

## Render a list on first load

In `app/routes/people/`, pair `page.zidren` with `server.rs`. Return an empty array when nothing matches.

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

`resource("/api/people", 60)` caches successful results for 60 seconds. Each mounted page holds up to 64 resolved URLs including query strings. The oldest entry goes first.

| Operation | Behavior |
| --- | --- |
| `price.load()` | Reuse a fresh cached response or request the URL again |
| `price.refresh()` | Evict the cached entry and start a fresh GET |
| `price.invalidate()` | Cancel the binding's pending request, evict its cache entry and clear its result without fetching |

Remounting or a successful server call clears the cache. Visible data stays until reload or invalidation. Leaving a page cancels browser requests, but writes may finish.

## Poll for updates

`resource("/api/jobs", { poll: 1000 })` fetches on mount, then every second. Valid intervals are 1000–2147483647 ms. Polls bypass cache, keep previous data visible, pause while hidden or pending and stop on unmount.

## Match Rust arguments

`quote.call(seats)` sends `{"seats":8}` when `seats` is 8. Match Rust parameters by name, once each, in any order. Bind expressions first. Use `.call()` for context alone. Define either `call` or `post` per route.

## Check requests before running

Run `zidren check` after changing `api.rs`.

| Change | Diagnostic |
| --- | --- |
| Replace `quote.call(seats)` with `quote.call()` | Expected `quote.call(seats)` |
| Initialize `seats` with `"3"` | Expected an integer, found a string |
| Write `quote.data.totla` | Unknown field. Available fields are `seats` and `total` |
| Write `person.department` in the search results | Unknown field. Available fields are `id`, `name` and `team` |

For field checks, return a local `Serialize` struct from `get` or `call`. Use the serialized JSON names. Query placeholders preserve type checks. Dynamic paths, imported types and `Data` limit inference.

Rust checks input at runtime. Missing, extra or mistyped arguments return 422. Successful calls return 201. Enforce permissions and ranges server-side.

## Sessions and errors

Local writes use the session cookie and a CSRF token. For private data, call `ctx.require_user()?` and scope queries to that account. Handle 403 for denied access, 422 for invalid input and 429 for rate limits.
