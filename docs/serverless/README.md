# Serverless deploy overview

Write public pages in `.zidren` or Markdown and Rust endpoints in `app/routes/api/**/api.rs`. Zidren generates the provider entry point.

## Choose a target

| Target | Pages | Backend |
| --- | --- | --- |
| [Vercel with GitHub Actions](vercel.md#deploy-directly-from-github-actions) | Static HTML and dynamic pages rendered on demand | GitHub builds and caches a Rust executable. Vercel runs it |
| [Static hosting](../deployment.md#static-site-generation) | Prerendered URLs | No function |
| [Native server](../deployment.md#build-and-run) or [Docker](../deployment.md#docker) | Full server rendering and loaders | Zidren's native runtime and services |

For a public profile at `/user/[id]`, choose the [Vercel Rust adapter](vercel.md#dynamic-pages) when new IDs must work immediately. Choose static hosting when the set of URLs is known at build time. For a dashboard that uses Zidren sessions, protected pages and ORM queries in a loader, choose Docker or a native executable.

## Build and request costs

GitHub Actions can reuse a prebuilt Rust function across UI changes. The first Rust build still needs Cargo on the runner. Vercel serves the uploaded files and runs the function for dynamic requests. [Build caches](vercel.md#when-rust-recompiles) and [HTTP caching](vercel.md#api-latency-and-caching) are independent.

## What changes on serverless

These limits apply to the standard generated adapters. A custom Rust backend supplies its own services and access checks.

| Feature | Behavior |
| --- | --- |
| Layouts, components, Markdown, translations and SEO | Available to rendered pages. Publish a new build to change their content |
| Dynamic parameters | Vercel Rust renders new parameter values on demand. Static builds need concrete URLs from rendered links or `static.paths` |
| Query values | Available during request-time rendering. Prerendered HTML is shared and has no request query at build time |
| Browser interactivity | State, events and API requests work. Links load full pages |
| Rust JSON APIs | Stateless handlers receive route parameters and query values. Writes support JSON decoding and validation |
| Native loaders and middleware | The exporter rejects `server.rs` and `app/middleware.rs` |
| Auth and protected pages | Built-in auth pages require the native server. Treat rendered pages as public |
| ORM, sessions, cache, storage and email | The generated API context exposes `params` and `query`. Native service methods such as `ctx.mail()` are unavailable |
| Native form actions, streaming, webhooks and realtime | Require a native server. JSON calls through `server()` are supported |
| Jobs and schedules | The exporter rejects `app/jobs.rs` and `app/schedule.rs`. There is no background worker |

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

Keep handlers self-contained. The adapters include Serde, JSON, routing and the stateless subset of `zidren_actions`. For shared modules, custom dependencies or database operations, choose a native server or integrate your own [custom Rust backend](vercel.md#custom-rust-backend). Keep pages and public files outside `/api`.

## Build and publish

Run `zidren deploy --target vercel --init --prebuilt` in the directory containing `zidren.toml`. Commit the generated workflow and `vercel.json`. Follow the [Vercel guide](vercel.md#deploy-directly-from-github-actions) to configure GitHub secrets and run **Deploy to Cloud** for preview or production.

## Cloudflare Workers

Use the Cloudflare target for stateless API routes and public pages backed by a
WebAssembly Worker. The generated package contains `wrangler.toml`,
`worker.mjs`, `api.wasm` and the static files under `public/`.

```sh
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler deploy --name my-zidren-app
```

Authenticate Wrangler with `npx wrangler login`, or provide the usual
`CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` environment variables in CI.
Cloudflare assets are served by the Worker, while `/api` and `/api/*` are sent
to the generated Rust API adapter. Rust handlers must remain stateless and use
the serverless-supported subset of Zidren APIs. Native services, persistent
local files and long-lived streams require a native or Docker deployment.

### Neon PostgreSQL on Cloudflare

Set the Worker secret `ZIDREN_DATABASE_URL` to a direct or pooled Neon PostgreSQL URL with an `ep-*.neon.tech` host. Apply the schema separately. See the [shared board example](../../examples/cloudflare-neon/README.md).

In a Cloudflare Rust API route, await one query at a time. Bind user input through PostgreSQL placeholders.

```rust
use zidren_actions::{Context, Data, Result};

pub async fn get(ctx: &Context) -> Result<Vec<Data>> {
    let title = ctx.query.get("title").unwrap_or_default();
    ctx.neon("SELECT id, title FROM zidren_items WHERE title = $1", &[title]).await
}
```

Each call sends a separate SQL-over-HTTP request and returns JSON rows. Use explicit SQL casts for non-text parameters when PostgreSQL cannot infer the type. Separate calls do not share a transaction. The Worker reads the secret at runtime. This API is specific to the Cloudflare adapter and does not provide native ORM models or sessions.
