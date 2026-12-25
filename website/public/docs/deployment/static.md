# Static hosting

Run `zidren build --static` to generate HTML and assets in `dist/static/`. A static file host can serve the result without a Zidren process or a Rust toolchain. Try it with a new minimal project.

```sh
zidren new handbook
cd handbook
zidren build --static
zidren preview --port 8080
```

Open [the guide](http://127.0.0.1:8080/guide/start/). Zidren writes the homepage to `index.html`, nested pages to directories such as `guide/start/index.html`, and a custom `app/routes/404.zidren` to `404.html`. Publish the contents of `dist/static/` at the site root. Enable directory indexes and configure the host to serve `404.html` for missing URLs. Use root-relative links for consistent behavior with trailing slashes.

## Dynamic paths

If new parameter values must work immediately after deployment, use [Vercel](/docs/serverless/vercel.md#dynamic-pages), [Cloudflare Workers](/docs/serverless/cloudflare.md#dynamic-pages) or a native server. Static hosting serves only the generated files.

Zidren follows root-relative links from layouts, Markdown and loops once per path. Queries, fragments and external links are ignored. Builds fail beyond 10,000 discovered pages or 64 levels.

Use `static.paths` for client-only links or to restrict a route. Explicit paths override discovery for that pattern.

```toml
static.paths = ["/guide/start", "/guide/components", "/guide/routing", "/guide/cli"]
```

Put this key before any TOML table headers. Use decoded paths without query strings, fragments, trailing slashes or route group names. Each dynamic route needs at least one linked, prerendered or listed URL. A route whose only parameter is `[locale]` expands automatically for every installed dictionary. For `/[locale]/posts/[slug]`, link or list each combination, for example `/en/posts/hello` and `/ro/posts/salut`.

## Rendering and rebuilds

Exports include layouts, metadata, scoped styles, translations, responsive images and `public/` assets. Hybrid and client pages keep local interactions. Links reload the page. Query values are empty at build time.

Use the executable build for Rust loaders, APIs, middleware, authentication, server actions, workers or schedules. Browser requests still need a reachable endpoint. Static files are public, so keep private data out of pages and assets.

Rebuilds replace `dist/static/`. Keep manual files elsewhere. Rendering errors and file collisions preserve the previous export.

Before publishing, check the [canonical URLs and sitemap](/docs/seo.md#verify-the-output). Include the deployment subdirectory in `seo.site_url` when hosting a project on GitHub Pages.
