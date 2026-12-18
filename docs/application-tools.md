# Rendering, navigation and application tools

Use a CLI built from this checkout. From the repository root, run `cargo build --locked -p zidren --bin zidren` and add `target/debug` to your PATH. The examples below use optional settings. Place top-level keys before any table headers in `zidren.toml`.

## Start a project and inspect a build

Run `zidren new` or `zidren new notes --interactive` to choose a template, port and prefetch settings. Studio includes accounts and SQLite. Use `zidren new notes` for scripts.

```sh
zidren new notes
cd notes
zidren build --static
zidren analyze
zidren preview --port 4173
```

[Preview](http://127.0.0.1:4173/) serves `dist/static` on loopback. Rebuild after edits. Analyze reports uncompressed sizes and estimates inline CSS and scripts. Run `zidren analyze dist` to include the binary.

## Navigation

```toml
[navigation_options]
prefetch = "hover"
transition_ms = 140
```

```zidren
<a href="/docs" prefetch="viewport">Read the guide</a>
<a href="/news" prefetch="hover">News</a>
<a href="/settings" prefetch="none">Settings</a>
```

Prefetch defaults to `none`. Hover includes focus. Viewport uses `IntersectionObserver`. External links, downloads and Data Saver are skipped.

Public responses last up to ten seconds. History visits fetch fresh data. Submissions and navigations clear the cache. Static and native navigation use document hints. Backend projects skip speculative requests. Enabling prefetch adds JavaScript.

Set `transition_ms = 0` to disable the default transition. For finer control define `@view-transition` in your CSS and style the view-transition pseudo-elements. Respect reduced motion in custom animations.

Place static markup in `app/routes/loading.zidren` or a nested file such as `app/routes/docs/loading.zidren`. Client navigation shows the closest matching status panel after 150 ms. Style `[data-zidren-loading]` in `app/global.css`. Full document loads use the browser's own loading behavior.

On the server, `app/routes/docs/404.zidren` handles unknown paths below `/docs`. Use `error.zidren` or `500.zidren` for render failures in production. Keep fallback pages independent of loader data. Development shows diagnostics. A static host uses its own error handling and the root `404.html`.

## Markdown and links

Write `app/routes/about/page.md` in place of `page.zidren`. Parent layouts, components, static exports and live reload work with Markdown routes. Use trusted project sources because raw HTML and component tags enter the template compiler.

```md
# About this project

Read the **guide** or inspect the example.

<Card title="Getting started" />

[Back home](/)
```

Fenced code, inline code, tables and strikethrough are supported. Keep component tags on separate lines with blank lines around them.

Set `strict_links = true` to check literal root-relative `href` paths against routes and assets at compile time. Validate dynamic links at runtime.

Strict links generate `crate::urls` helpers. For `/items/[id]`, `to_items_by_id("tea pot")` returns `Some("/items/tea%20pot")`. Each parameter takes `&str`. Empty or invalid segments return `None`. Use `to_home()` for root. Helper names must be unique.

## Mix prerendering and live requests

```toml
[hybrid]
paths = ["/", "/prices"]
revalidate = 60
data = { "/prices" = "feeds/prices.json" }
```

Prerender only public pages without loaders, enhanced actions, authentication or client state. Other routes keep their normal handlers.

Read `{"amount": 12}` from `feeds/prices.json` with `<p>{data.amount}</p>`. Keep the file relative to the server working directory.

The first request after expiry refreshes HTML per process. Failed refreshes keep the last valid result. `X-Zidren-Cache` reports `hit`, `regenerated` or `stale`. Zero seconds keeps the build snapshot. Static hosts require a rebuild.

## Islands and deferred JavaScript

```toml
render = "server"

[islands]
Counter = "visible"
```

Create `app/components/Counter.zidren`.

```zidren
<script>
  let mut count = 0
</script>
<button onclick={() => count += 1}>Count {count}</button>
```

Use `<Counter />` in your server page. The HTML arrives with the page. A small module loads the interactive runtime on demand. Each instance has its own state. Choose `visible`, `idle` or `load` for activation. Use independent components without parent bindings, enhanced actions or layout scripts. Hybrid and client pages continue to mount their own component trees. Serve modules over HTTP for local testing.

Static exports select runtime features for each route, including its layouts, components and slots. Routes with identical JavaScript share the same content-hashed file. Client-routed server applications keep one shared runtime.

## REST API reference and validation

Set `openapi = true` at the top level and restart the server. Visit `/openapi.json` for the OpenAPI 3.1 document and `/swagger` for Swagger UI. This exposes the route inventory. Swagger UI loads its assets from jsDelivr. The generator reads public handlers from `api.rs`, including named `call` arguments and bracket path parameters. Dynamic JSON and unsupported Rust types use open schemas. Existing authentication and CSRF requirements still apply to actual requests.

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

## WebSockets, server events and streaming HTML

Run `zidren dev` in [examples/realtime](../examples/realtime). Open two tabs and send a message. The example uses both transports so you can compare them. For a bidirectional chat, use the socket alone. For a read-only feed, subscribe with SSE and publish from a Rust action or job.

### Connect a page

Use hybrid or client rendering for live bindings. Both paths must be fixed, root-relative URLs on the current origin. The compiler supplies the browser code. No separate JavaScript file is required.

**app/routes/page.zidren**

```zidren
<script>
  let chat = websocket("/socket")
  let feed = sse("/feed")
  let mut message = ""
  fn send() {
    chat.send(message)
    message = ""
  }
</script>

<main>
  <h1>Live announcements</h1>
  <p>Open two tabs and send a message. Everyone on this server can read the feed.</p>
  <form onsubmit|preventDefault={send}>
    <input required maxlength="200" aria-label="Message" bind:value={message} />
    <button disabled={!chat.connected || !feed.connected}>Send</button>
  </form>
  <p role="status">{chat.error} {feed.error}</p>
  <p>WebSocket <output>{chat.data}</output></p>
  <p>Server events <output>{feed.data}</output></p>
</main>
```

Each binding exposes `.connected`, `.loading`, `.error` and `.data` (the latest text message, initially empty). Only WebSockets support `.send(value)`. Sending while disconnected sets an error. Messages are never queued for replay. A disconnected socket retries after 500 ms with exponential backoff capped at 30 seconds. SSE uses the browser's EventSource retry behavior. Navigation closes both connections. Static export requires removing these live bindings.

### Define the endpoints

Declare one shared channel in the application's Rust module. Call `NEWS.publish("Report ready")` from Rust to notify current subscribers. A channel keeps a bounded buffer of 64 messages within one server process. Slow clients can miss messages.

**app/lib.rs**

```rust
use zidren_actions::Channel;

pub static NEWS: Channel = Channel::new();
```

**app/routes/socket/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Socket};

pub fn websocket(_ctx: &HttpContext) -> Result<Socket> {
    Ok(NEWS.socket(|text| {
        let message = text.trim();
        if message.is_empty() || message.chars().count() > 200 {
            return None;
        }
        Some(message.to_owned())
    }))
}
```

**app/routes/feed/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Stream};

pub fn sse(_ctx: &HttpContext) -> Result<Stream> {
    Ok(NEWS.events())
}
```

A route accepts one GET handler among `get`, `websocket`, `sse` and `stream`. Zidren resolves route parameters and runs page middleware before opening the connection. Use `&HttpContext` for a lightweight endpoint or `&Context` for database and session access. Authorize the subscription before returning the socket or stream. Access checks run at connection time. Capture only the owned values you need for message validation. A shared channel broadcasts accepted text to everyone subscribed, including its sender.

The WebSocket handshake requires a matching browser origin. Text messages are limited to 64 KiB. The example also limits connection attempts in [middleware](../examples/realtime/app/middleware.rs) and discards blank or oversized announcements. The filter runs on the async worker, so keep it short and avoid blocking I/O.

For progressive HTML responses, define a separate `stream` handler in `api.rs` and return `zidren_actions::stream_html`.

For custom Axum integrations the existing `app/realtime.rs` router remains available. Those low-level routes run outside the usual Zidren middleware and session pipeline and need their own access checks.

## Command plugins

Add trusted programs to `zidren.toml`. Each array starts with the executable followed by individual arguments. Run a named plugin with `zidren plugin docs`. Additional command-line arguments are forwarded. The process receives its name in `ZIDREN_PLUGIN` and runs in the project directory.

```toml
[plugins]
docs = ["cargo", "run", "--manifest-path", "tools/sitegen/Cargo.toml", "--", "generate"]
before_build = ["python", "scripts/prepare.py"]
after_build = ["python", "scripts/verify.py"]
```

The two build hooks run automatically around `zidren build` and `zidren build --static`. A failed hook stops the command. Review the project configuration and scripts before building an unfamiliar checkout.
