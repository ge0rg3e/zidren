# Serverless deploy overview

Write public pages in `.zidren` or Markdown and Rust endpoints in `app/routes/api/**/api.rs`. Zidren generates the provider entry point.

## Choose a target

| Target | Pages | Backend |
| --- | --- | --- |
| [Vercel with GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) | Static HTML and dynamic pages rendered on demand | GitHub builds and caches a Rust executable. Vercel runs it |
| [Cloudflare Workers](/docs/serverless/cloudflare.md) | Prerendered HTML and static assets | Rust APIs run as WebAssembly with dynamic route parameters |
| [Static hosting](/docs/deployment/static.md) | Prerendered URLs | No function |
| [Native server](/docs/deployment/native.md) or [Docker](/docs/deployment/docker.md) | Full server rendering and loaders | Zidren's native runtime and services |

For a public profile at `/user/[id]`, choose the [Vercel Rust adapter](/docs/serverless/vercel.md#dynamic-pages) when new IDs must work immediately. Choose static hosting when the set of URLs is known at build time. For a dashboard that uses Zidren sessions, protected pages and ORM queries in a loader, choose Docker or a native executable.

## Build and request costs

The Vercel workflow can [reuse a Rust executable](/docs/serverless/vercel.md#when-rust-recompiles) across UI changes. The Cloudflare workflow compiles Rust APIs to WebAssembly on each fresh runner. Build caches affect deployment time. Both adapters send `Cache-Control: no-store` on successful JSON API responses.

## What changes on serverless

With Zidren 0.5.2, both providers resolve new API parameters at request time. For example, `/api/user/42` works as soon as the record exists. Whether `/user/42` needs a new build depends on the provider.

| Feature | [Vercel](/docs/serverless/vercel.md) | [Cloudflare Workers](/docs/serverless/cloudflare.md) |
| --- | --- | --- |
| Dynamic pages | The Rust function renders new IDs on demand. Prerendered URLs take priority. | Publish each URL through a rendered link or [static.paths](/docs/deployment/static.md#dynamic-paths). |
| Page query values | Pages rendered on demand can read the request query. Prerendered HTML is shared. | Pages are prerendered. Read request queries in an API handler. |
| Rust APIs | The function runs a native Rust executable. | The Worker runs Rust compiled to WebAssembly. |

### Supported on both providers

| Feature | Behavior |
| --- | --- |
| Pages | Layouts, components, Markdown, translations and SEO work. Publish a new build to update them. |
| Browser interactivity | State, events and API calls work. Links load full pages. |
| [JSON APIs](/docs/api.md) | Read `ctx.params` and `ctx.query` in sync or async handlers. Use `get`, `post`, `put`, `patch`, `delete` or a typed `call` through `server()`. Zidren’s browser client handles CSRF for writes. |
| [Neon SQL](/docs/serverless/cloudflare.md#connect-neon) | Set `ZIDREN_DATABASE_URL` at runtime. Use `ctx.sql()` with bound parameters in async `HttpContext` handlers. Apply the schema separately. |
| [Email authentication](/docs/authentication.md#email-auth-on-serverless) | Zidren generates endpoints for the sign-up, sign-in and sign-out forms you use. Check the session with `GET /api/auth/session`. |
| Private data | Rendered HTML is public. Call `ctx.require_user().await?` in each private handler and filter records by the returned user ID. |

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
