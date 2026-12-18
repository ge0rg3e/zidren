# Serverless deploy overview

Zidren prerenders public pages and discovers Rust JSON handlers under `app/routes/api/`. [Vercel](vercel.md) runs them as a native Rust function. [Cloudflare](cloudflare.md) runs them as WebAssembly inside a Worker. Zidren generates the provider entry points. On Vercel, a dynamic page can also create a Rust function without an API route.

## What changes on serverless

| Feature | Behavior |
| --- | --- |
| Layouts, Markdown, translations, SEO and custom 404 pages | Generated at build time. Rebuild to publish content changes. |
| Dynamic routes | The Vercel Rust adapter renders new parameter values on demand. Cloudflare, JavaScript adapters and static exports require concrete paths from links or `static.paths`. |
| Hybrid and client pages | Local state, events and browser requests work. Links load full pages. |
| Request-time rendering | The Rust page fallback receives path parameters and query values. Prerendered HTML is shared across visitors and has no request query at build time. |
| Rust APIs | Stateless JSON routes support path parameters, query strings, JSON bodies and validation. |
| Rust loaders and middleware | The export rejects `server.rs` and `app/middleware.rs`. |
| Authentication and protected pages | Built-in auth routes block export. Every generated file is public. Keep private data behind an authenticated API. |
| Server actions, streaming, webhooks and realtime bindings | These require the Zidren server and block export. |
| Jobs and schedules | The export rejects `app/jobs.rs` and `app/schedule.rs`. There is no background worker in the package. |
| Email | The serverless context has no `ctx.mail()`. Sending email through Zidren's SMTP transport and previewing messages in its local inbox require the native server. |
| ORM, sessions, cache and private storage | The serverless context exposes only `params` and `query`. Use a native server for the built-in stateful services. |

Use the provider deployment command for API projects. The standalone `zidren build --static` command rejects Rust handlers. See [static site generation](../deployment.md#static-site-generation) for path discovery and output rules. If the application depends on the Rust backend, choose a [native build](../deployment.md#build-and-run) or [Docker](../deployment.md#docker).

## Rust API

Use your existing `api.rs` files. For example, save this handler in `app/routes/api/hello/api.rs`.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let name = ctx.query.get("name").unwrap_or("World");
    Ok(json!({ "greeting": format!("Hello, {name}!") }))
}
```

Open `/api/hello?name=Ada` to get `{"greeting":"Hello, Ada!"}`. You can also use `resource("/api/hello")` in a page. For writes, use `server()` with a typed `call` function or use a JSON handler named `post`, `put`, `patch` or `delete`. Zidren's browser runtime handles the CSRF token.

Keep handlers self-contained. The adapters include Serde, JSON, routing and the stateless subset of `zidren_actions`. Shared modules in `app/lib.rs`, custom dependencies and database operations require a native server. Keep pages and public files outside `/api`. Projects that already supply `app/serverless.mjs` can keep it as an alternative to Rust routes.
