# Serverless deploy overview

Write public pages in `.zidren` or Markdown and Rust endpoints in `app/routes/api/**/api.rs`. Zidren generates the provider entry point.

## Choose a target

| Target | Pages | Backend |
| --- | --- | --- |
| [Vercel with GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) | Static HTML and dynamic pages rendered on demand | GitHub builds and caches a Rust executable. Vercel runs it |
| [Cloudflare Workers](/docs/serverless/cloudflare.md) | Static HTML and dynamic pages rendered on demand | Rust pages and APIs run as WebAssembly |
| [Static hosting](/docs/deployment/static.md) | Prerendered URLs | No function |
| [Native server](/docs/deployment/native.md) or [Docker](/docs/deployment/docker.md) | Full server rendering and loaders | Zidren's native runtime and services |

For a public profile at `/user/[id]`, choose [Vercel](/docs/serverless/vercel.md#dynamic-pages) or [Cloudflare Workers](/docs/serverless/cloudflare.md#dynamic-pages) when new IDs must work immediately. Choose static hosting when the set of URLs is known at build time. For a dashboard that uses Zidren sessions, protected pages and ORM queries in a loader, choose Docker or a native executable.

## Build and request costs

The Vercel workflow can [reuse a Rust executable](/docs/serverless/vercel.md#when-rust-recompiles) across UI changes. The Cloudflare workflow compiles Rust APIs to WebAssembly on each fresh runner. Build caches affect deployment time. Both adapters send `Cache-Control: no-store` on successful JSON API responses.

## What changes on serverless

Both providers can serve a new page like `/user/42` and a new API URL like `/api/user/42` without a rebuild.

| Feature | [Vercel](/docs/serverless/vercel.md) | [Cloudflare](/docs/serverless/cloudflare.md) |
| --- | --- | --- |
| Pages | Static or on demand | Static or on demand |
| Query values | Dynamic pages and APIs | Dynamic pages and APIs |
| Rust APIs | Native executable | WebAssembly |

Prerendered URLs take priority on both providers. [Cloudflare on-demand pages](/docs/serverless/cloudflare.md#dynamic-pages) require a build from source. The 0.5.2 release supports prerendered pages and dynamic APIs.

### Supported on both providers

- **Pages and UI.** Layouts, components, Markdown, translations and SEO work on both. State and events run in the browser. Links load full pages.
- **[JSON APIs](/docs/api.md).** Read `ctx.params` and `ctx.query` in sync or async handlers. Zidren’s browser client handles CSRF for writes.
- **[Neon SQL](/docs/serverless/cloudflare.md#connect-neon).** Set `ZIDREN_DATABASE_URL` at runtime and apply your schema separately. Use `ctx.sql()` in async `HttpContext` handlers.
- **[Email auth](/docs/authentication.md#email-auth-on-serverless).** Zidren generates routes for sign-up, sign-in and sign-out forms. Check the session with `GET /api/auth/session`.
- **Private data.** Rendered HTML is public. Call `ctx.require_user().await?` and filter records by the returned user ID in each private handler.

### Native server features

Use a [native server](/docs/deployment/native.md) or [Docker](/docs/deployment/docker.md) for these features. The generated adapters have the following limits.

- **Loaders and actions.** The exporter rejects `server.rs`, `app/middleware.rs` and native form actions.
- **Accounts and services.** Server-rendered session data, social sign-in, two-factor challenges, the native ORM, cache, storage and mail services are unavailable.
- **Streaming and background work.** The exporter rejects stream, SSE, WebSocket and webhook handlers, plus `app/realtime.rs`, `app/jobs.rs` and `app/schedule.rs`.

Keep secrets in the provider's runtime environment. Anything in `public/` or rendered into HTML can reach the browser. A URL parameter identifies a requested value and cannot establish authorization.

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

Keep handlers self-contained. The adapters include Serde, JSON, routing and the HTTP features listed above. For shared modules, custom dependencies or native ORM models, choose a native server or integrate your own [custom Rust backend](/docs/serverless/vercel.md#custom-rust-backend). Keep pages and public files outside `/api`.

## Build and publish

For [Cloudflare Workers](/docs/serverless/cloudflare.md), use `zidren deploy --target cloudflare` or the GitHub Action.

Run `zidren deploy --target vercel --init --prebuilt` in the directory containing `zidren.toml`. Commit the generated workflow and `vercel.json`. Follow the [Vercel guide](/docs/serverless/vercel.md#deploy-directly-from-github-actions) to configure GitHub secrets and run **Deploy to Cloud** for preview or production.
