# Rendering, navigation and application tools

Use a CLI built from this checkout. From the repository root, run `cargo install --locked --path crates/zidren-cli`. The examples below use optional settings. Place top-level keys before any table headers in `zidren.toml`.

## Start a project and inspect a build

Run `zidren new` for prompts, or `zidren new notes --interactive` to supply the directory up front. The minimal template starts with a small site. Studio includes accounts and SQLite. You can also choose the development port and the default prefetch behavior. Existing scripts can keep using `zidren new notes`.

```sh
zidren new notes
cd notes
zidren build --static
zidren analyze
zidren preview --port 4173
```

Open [the preview](http://127.0.0.1:4173/). Preview binds to loopback and serves the files in `dist/static`, including directory indexes and a custom 404. Rebuild after edits. Analyze lists file sizes, the approximate inline style and script bytes in HTML files, and the total size before compression. Pass another directory such as `zidren analyze dist` to include the standalone binary.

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

Prefetch defaults to `none`. Hover also responds to keyboard focus. Viewport uses IntersectionObserver. The helper skips cross-origin links, downloads and browsers reporting Data Saver. It bounds pending hints and reuses a public navigation response for up to ten seconds. History visits still load fresh data. Submissions and completed navigations clear the cache. Static exports and native navigation use browser document hints. Backend projects skip speculative requests. Enabling prefetch adds a small script even to server-rendered pages.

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

Set `strict_links = true` to check literal root-relative `href` values against routes and assets during project compilation. Runtime expressions still need runtime checks. The language server suggests page paths inside `href` and strategies inside `prefetch`. Rebuild or update the Zidren language server in VS Code to use the new completions.

With strict links enabled the application build also generates Rust helper functions in `crate::urls`. For `app/routes/items/[id]/page.zidren`, call `crate::urls::to_items_by_id("tea pot")` for `Some("/items/tea%20pot")`. Invalid or empty segments return `None`. Each parameter takes one `&str`. The root helper is `to_home()`. Routes that normalize to the same helper name must be renamed.

## Mix prerendering and live requests

```toml
[hybrid]
paths = ["/", "/prices"]
revalidate = 60
data = { "/prices" = "feeds/prices.json" }
```

The standalone build embeds HTML for the selected public paths. Other routes still use their normal request handlers. This setting is independent of the `hybrid` rendering mode for browser interactivity. Choose pages without loaders, enhanced actions, authentication or client-side state. Never include private data in a prerendered page.

For `feeds/prices.json` containing `{"amount": 12}`, use `<p>{data.amount}</p>` in the pricing template. Keep that JSON file at the same relative path under the server's working directory for updates. On the first request after the interval in seconds, Zidren renders the page again from the current file. Requests to that page share the result. A failed refresh retains the last valid HTML. Inspect `X-Zidren-Cache` for `hit`, `regenerated` or `stale`. The default interval of zero preserves the build snapshot. The refreshed cache lives in each server process. A static file host needs a new build to publish changes.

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
  <a href="/progress" data-reload>Stream a report</a>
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

### Stream an HTML response

Use a native link with `data-reload` to open a streamed document. Escape user text with `zidren_actions::escape_html` before sending it.

**app/routes/progress/api.rs**

```rust
use zidren_actions::{HttpContext, Result, Stream, stream_html};

pub fn stream(_ctx: &HttpContext) -> Result<Stream> {
    Ok(stream_html(
        "<!doctype html><title>Report</title><main><h1>Report</h1>",
        |out| async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let _ = out.send("<p>Finished</p></main>".into()).await;
        },
    ))
}
```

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
