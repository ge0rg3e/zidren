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

Run `zidren dev` in [examples/realtime](../examples/realtime). Open two tabs. Send a message through `/socket` and watch the shared feed at `/feed` update through EventSource. Open `/progress` to see the server send the report shell while the rest is still being prepared.

Define `pub fn routes(router: axum::Router) -> axum::Router` in `app/realtime.rs`. Zidren enables Axum WebSockets for this module. Use `zidren_server::events` with a Tokio broadcast receiver and `zidren_server::stream_html` with a shell and an asynchronous producer. The producer receives a bounded sender. Escape text with `zidren_server::html_text` before including it in markup. Streaming is explicit in these endpoints. Ordinary page templates render in one pass.

These custom routes run directly on the HTTP router, outside the standard page middleware and session pipeline. Apply your own access checks and limits. The example is a public in-memory feed for one process. It validates browser origins and limits incoming messages. Static exports cannot run realtime endpoints.

## Command plugins

Add trusted programs to `zidren.toml`. Each array starts with the executable followed by individual arguments. Run a named plugin with `zidren plugin docs`. Additional command-line arguments are forwarded. The process receives its name in `ZIDREN_PLUGIN` and runs in the project directory.

```toml
[plugins]
docs = ["cargo", "run", "--manifest-path", "tools/sitegen/Cargo.toml", "--", "generate"]
before_build = ["python", "scripts/prepare.py"]
after_build = ["python", "scripts/verify.py"]
```

The two build hooks run automatically around `zidren build` and `zidren build --static`. A failed hook stops the command. Review the project configuration and scripts before building an unfamiliar checkout.
