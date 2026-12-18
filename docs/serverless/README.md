# Serverless deploy overview

Zidren renders public HTML at build time. The provider serves those files and can run a JavaScript function for requests under `/api`. Choose [Vercel](vercel.md) for Git imports or CLI deployments, or [Cloudflare Workers](cloudflare.md) for deployment with Wrangler.

## What changes on serverless

| Feature | Behavior |
| --- | --- |
| Layouts, Markdown, translations, SEO and custom 404 pages | Generated at build time. Rebuild to publish content changes. |
| Dynamic routes | Only exported URLs exist. List paths that the crawler cannot discover in `static.paths`. |
| Hybrid and client pages | Local state, events and browser requests work. Links load full pages. |
| Request-time rendering | HTML is shared across visitors. Query values are empty during rendering. Read the URL in the browser or the optional API for request-specific data. |
| Rust loaders, APIs and middleware | The export rejects `server.rs`, `api.rs` and `app/middleware.rs`. |
| Authentication and protected pages | Built-in auth routes block export. Every generated file is public. Keep private data behind an authenticated API. |
| Server actions, typed server calls and realtime bindings | These require the Zidren server and block export. |
| Jobs and schedules | The export rejects `app/jobs.rs` and `app/schedule.rs`. There is no background worker in the package. |
| ORM, sessions, cache and private storage | The JavaScript handler has no access to Zidren's Rust services. Use provider bindings or an external service for persistent data. |

Run `zidren build --static` to check page compatibility before configuring a provider. See [static site generation](../deployment.md#static-site-generation) for path discovery and output rules. If the application depends on the Rust backend, choose a [native build](../deployment.md#build-and-run) or [Docker](../deployment.md#docker).

## Optional API

Add a self-contained `app/serverless.mjs` to handle `/api` and `/api/*` on both providers. This reserves those paths, so move any conflicting pages or public assets. Omit the file for an assets-only deployment.

```js
export default async function handle(request, env) {
  const url = new URL(request.url)
  if (request.method === "GET" && url.pathname === "/api/hello") {
    return Response.json({ greeting: env.GREETING || "Hello" })
  }
  return new Response("Not found", { status: 404 })
}
```

The handler receives a Web Request and returns a Response. Set secrets on the provider. For portable code, use Web APIs and bundle dependencies into the module beforehand. Local packages copy only this module outside `public/`. The native Zidren dev server does not run it.

After starting the provider's development server, open `/api/hello` on its local URL. The example returns `{"greeting":"Hello"}` unless you set `GREETING`.
