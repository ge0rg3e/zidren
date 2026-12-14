# Build a reactive full-stack page

Run `zidren dev` in [examples/launch](../examples/launch) and open [the planner](http://127.0.0.1:3015/). Set the seat count to eight, request a quote and follow the summary link. The quote is computed by Rust. The seat count is shared by the picker and the summary in the same tab.

## HTTP playground

Open [the HTTP playground](http://127.0.0.1:3015/http). The page calls `http("api/preview").get()` on mount. Edit the title and try POST, PUT and PATCH. Clear the title to see a 422 validation error. DELETE previews a removal. The example stores no changes.

Compare the [client](../examples/launch/app/routes/http/page.zidren) with the [Rust handlers](../examples/launch/app/routes/api/preview/api.rs). See [HTTP requests](requests.md#http-client) for external URLs, headers, query options and timeouts.

## Mutable lists

In a reactive loop, use the item itself or a direct field such as `(member.id)` as the key. Each key must be a unique string or safe integer. The [release checklist](../examples/playground/app/routes/list/page.zidren) uses unique task names. Reversing the list moves the existing rows, including their checkbox state.

```svelte
<script>
  let mut tasks = ["Design", "Engineering"]
  let mut title = ""
  fn add() {
    tasks.push(title.trim())
    title = ""
  }
</script>
<input bind:value={title} />
<button disabled={title.trim().is_empty() || tasks.contains(title.trim())} onclick={add}>Add</button>
<button onclick={() => tasks.reverse()}>Reverse</button>
<button onclick={() => tasks.clear()}>Clear</button>
{#each tasks as task, i (task)}
  <label><input type="checkbox" />{task}</label>
  <button onclick={() => tasks.remove(i)}>Remove</button>
{:else}
  <p>No tasks yet.</p>
{/each}
```

Omit the key for positional updates. The index is zero-based. Use a new array assignment to replace the entire list.

## Share state and run effects

```svelte
<script>
  let mut seats = store("seats", 3)
  let mut currency = context("currency", "USD")
  let mut large = false
  fn classify() { large = seats > 5 }
  effect(classify)
</script>
<SeatPicker />
```

In [SeatPicker.zidren](../examples/launch/app/components/SeatPicker.zidren), read the same values with `let mut count = store("seats")` and `let mut unit = context("currency")`. Use `let mut` and a literal identifier such as `"seatCount"` for both stores and context. Declare a default before reading a shared name without one. A context belongs to its subtree. A descendant can provide its own value. A store is shared across the page and survives ordinary client navigation. Initialize it on every independently accessible route for first loads and server rendering. Full reloads, session resets and organization switches discard client state. Keep private data on the server.

Define a handler before passing it to `on_mount(handler)`, `effect(handler)` or `on_destroy(handler)`. Hooks run in the browser. Effects track the bindings they read. Avoid writing back into an effect's own dependencies. Hooks follow the mounted page program, so replacing that program during navigation, form updates or live editing runs cleanup and mounts again. Declare hooks and resources outside reactive lists.

### Try the lifecycle hooks

Put this example in `app/routes/counter/page.zidren`. In a hybrid or client page, the first mount changes the label to **Ready**. Click **Add** twice to change the label from **Small team** to **Large team**. Follow the link and return using client navigation. The store retains the number of seats and the cleanup handler records the last count.

```zidren
<script>
  let mut seats = store("counterSeats", 4)
  let mut previous = store("lastSeats", 0)
  let mut ready = false
  let mut large = false
  fn start() { ready = true }
  fn classify() { large = seats > 5 }
  fn leave() { previous = seats }
  on_mount(start)
  effect(classify)
  on_destroy(leave)
</script>
{#if ready}<p>Ready</p>{/if}
<p>{seats} seats · {#if large}Large team{:else}Small team{/if}</p>
<p>Last visit ended with {previous} seats.</p>
<button onclick={() => seats += 1}>Add</button>
<a href="/">Home</a>
```

## Load data and call Rust

See [Requests and server functions](requests.md) for a complete client and server example, response fields and cache behavior.

Place a public `get` and a public `call` function in [app/routes/api/estimate/api.rs](../examples/launch/app/routes/api/estimate/api.rs).

```rust
use serde::Serialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Serialize)]
pub struct Estimate { total: i64 }

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({"price": 12}))
}

pub fn call(_: &Context, seats: i64) -> Result<Estimate> {
    if !(1..=100).contains(&seats) {
        return Err(invalid("Choose 1 to 100 seats."));
    }
    Ok(Estimate { total: seats * 12 })
}
```

```svelte
<script>
  let mut seats = 3
  let plans = resource("/api/estimate", 60)
  let quote = server("/api/estimate")
</script>
{#if plans.loading}
  <p>Loading pricing…</p>
{:else if plans.error != ""}
  <p role="alert">{plans.error}</p>
{:else if plans.status == 200}
  <p>{plans.data.price} per seat</p>
{/if}
<input type="number" bind:value={seats} />
<button disabled={quote.loading} onclick={() => quote.call(seats)}>Get quote</button>
{#if quote.error != ""}
  <p role="alert">{quote.error}</p>
{:else if quote.status == 201}
  <output>{quote.data.total}</output>
{/if}
```

Resources start a same-origin GET when the page mounts. The optional cache duration is in seconds and defaults to zero. Within the mounted page, `.load()` reuses a fresh result, `.refresh()` requests new data and `.invalidate()` clears the result and cancels pending work. Successful server calls clear the page's resource cache. Use a loader in `server.rs` for data needed during server rendering.

The compiler generates the POST adapter from the Rust signature. Use distinct local binding names matching the parameter names after `Context`. The browser submits JSON with a CSRF header. The adapter deserializes each argument into its declared type and serializes the result. Missing, extra and mistyped fields produce HTTP 422. Use either `call` or `post` on a route. Check authorization and business rules in Rust.

## Validate forms

For a working example with both files and the complete rule list, see [field validation](full-stack.md#field-validation).

In a [server action](../examples/launch/app/routes/server.rs), apply rules in order. The first failing rule per field is available as `{form.errors.project}` or `{form.errors.channel}`.

```rust
form.validate(&[
    ("project", Rule::Required),
    ("project", Rule::Count(1, 1)),
    ("project", Rule::Max(40)),
    ("channel", Rule::Count(1, 2)),
    ("channel", Rule::OneOf(&["Web", "Mobile"])),
])?;
let selected = form.all("channel");
```

Import `Rule` from `zidren_actions`. Use `Min` and `Max` for character lengths, `Integer(min, max)` for a numeric range and `Matches("password")` for confirmation. Pair optional checks with `Required` when a value must exist. `form.get` and `form.parse` require single values. Repeated action names, CSRF fields and built-in authentication fields are rejected.

## Intercept requests

Add [app/middleware.rs](../examples/launch/app/middleware.rs) and restart the development server.

```rust
use zidren_actions::{Context, Request, Result, organizations::Role};

pub fn handle(ctx: &Context, req: &Request<'_>) -> Result<()> {
    if req.route == "/private" {
        ctx.require_user()?;
    }
    if req.route == "/admin" {
        ctx.require_role(Role::Admin)?;
    }
    if req.route == "/api/estimate" && req.method == "POST" {
        req.limit("quotes", 10, 60)?;
    }
    Ok(())
}
```

Middleware runs before matched application pages and APIs. It receives the route pattern, decoded path, method, headers and socket peer. Static assets and reserved framework endpoints bypass it. The fixed window above allows ten requests per peer per minute in this server process. A reverse proxy can make multiple visitors share one peer. Use [organization transactions](organizations.md) to recheck access when writing.

Use `req.route` to match a pattern such as `/projects/[id]` and `req.path` for the decoded URL path such as `/projects/42`. Read the parameter through `ctx.params`. Returning `Ok(())` continues to the handler. `require_role` checks the minimum role in the active organization, so an owner also passes an admin check. A missing session or insufficient role produces HTTP 403.

The limiter counts requests by bucket name and peer IP. Routes using the same bucket share the counter. Requests over the maximum return HTTP 429. Restarting a process clears its counters. Use a shared gateway for a limit across multiple processes.

## Verify the example

Run `zidren build` in `examples/launch`, then `python tests/launch.py` from the repository root with Python Playwright and Chromium installed. The test uses disposable storage.
