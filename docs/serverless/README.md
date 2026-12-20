# Serverless deploy overview

Write public pages in `.zidren` or Markdown and Rust endpoints in `app/routes/api/**/api.rs`. Zidren generates the provider entry point.

## Choose a target

| Target | Pages | Backend |
| --- | --- | --- |
| [Vercel with GitHub Actions](vercel.md#deploy-directly-from-github-actions) | Static HTML and dynamic pages rendered on demand | GitHub builds and caches a Rust executable. Vercel runs it |
| [Cloudflare Workers](#cloudflare-workers) | Static HTML and dynamic pages rendered on demand | Rust pages and API routes compiled to WebAssembly |
| [Static hosting](../deployment.md#static-site-generation) | Prerendered URLs | No function |
| [Native server](../deployment.md#build-and-run) or [Docker](../deployment.md#docker) | Full server rendering and loaders | Zidren's native runtime and services |

For a public profile at `/user/[id]`, choose [Cloudflare Workers](#cloudflare-workers) or [Vercel](vercel.md#dynamic-pages) when new IDs must work immediately. Choose static hosting when the set of URLs is known at build time. For a dashboard that uses Zidren sessions, protected pages and ORM queries in a loader, choose Docker or a native executable.

## Build and request costs

GitHub Actions can reuse a prebuilt Rust function across UI changes. The first Rust build still needs Cargo on the runner. Vercel and Cloudflare serve uploaded assets and run the generated function for dynamic requests. [Build caches](vercel.md#when-rust-recompiles) and [HTTP caching](vercel.md#api-latency-and-caching) are independent.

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

Keep handlers self-contained. The adapters include Serde, JSON, routing and the stateless subset of `zidren_actions`. For shared modules, custom dependencies or native ORM models, choose a native server or integrate your own [custom Rust backend](vercel.md#custom-rust-backend). Keep pages and public files outside `/api`.

## Build and publish

Run `zidren deploy --target vercel --init --prebuilt` in the directory containing `zidren.toml`. Commit the generated workflow and `vercel.json`. Follow the [Vercel guide](vercel.md#deploy-directly-from-github-actions) to configure GitHub secrets and run **Deploy to Cloud** for preview or production.

## Cloudflare Workers

Zidren prerenders public pages and compiles dynamic routes and Rust APIs into a WebAssembly Worker. A project with only static pages ships just the assets and Wrangler configuration.

Save this in `app/routes/user/[id]/page.zidren`. No API handler or extra configuration is needed.

```zidren
<h1>User {params.id}</h1>
<p>Selected tab: {query.tab}</p>
```

Open `/user/42?tab=activity` after deployment. The Worker renders new IDs on demand. A matching prerendered URL from `static.paths` or a rendered link takes priority and has no request query. Leave query-dependent URLs out of the prerendered set.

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

## Portable Neon queries

Use the same async Rust API route on the native server, Docker, Vercel and Cloudflare. Use `HttpContext` for JSON handlers that only need HTTP and Neon. This keeps local builds independent of the native ORM. See the [shared board](../../examples/cloudflare-neon/README.md).

Set `ZIDREN_DATABASE_URL` in the server environment or hosting provider’s runtime secrets. Use a direct or pooled Neon PostgreSQL URL with an `ep-*.neon.tech` host. Apply the schema separately.

```rust
use zidren_actions::{HttpContext, Data, Result};

pub async fn get(ctx: &HttpContext) -> Result<Vec<Data>> {
    let title = ctx.query.get("title").unwrap_or_default();
    ctx.sql("SELECT id, title FROM zidren_items WHERE title = $1", &[title]).await
}
```

Await one query at a time. Bind text values through PostgreSQL placeholders and use explicit casts when PostgreSQL cannot infer a type. Each call returns JSON rows over a separate Neon HTTP request. Calls do not share a transaction. Native ORM models and sessions still require the native server or Docker.
