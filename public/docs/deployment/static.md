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

If new parameter values must work immediately after deployment, use [Vercel dynamic pages](/docs/serverless/vercel.md#dynamic-pages) or a native server. Static hosting serves only the generated files.

With the [development build](/docs/installation.md#development-build), Zidren follows rendered links that start with `/` to discover dynamic pages. For example, an index linking to `/posts/hello` and `/posts/news` generates both pages for `app/routes/posts/[slug]/page.zidren`. Links from layouts, Markdown and rendered loops work too. The build skips external links, ignores queries and fragments, and visits each URL once. Discovery stops with an error above 10,000 discovered pages or 64 levels.

Use `static.paths` for pages reachable only through client-side code or to restrict a route to specific URLs. An explicit list takes precedence for that route pattern. Other patterns can still be discovered automatically.

```toml
static.paths = ["/guide/start", "/guide/components", "/guide/routing", "/guide/cli"]
```

Put this key before any TOML table headers. Use decoded paths without query strings, fragments, trailing slashes or route group names. Each dynamic route needs at least one linked, prerendered or listed URL. A route whose only parameter is `[locale]` expands automatically for every installed dictionary. For `/[locale]/posts/[slug]`, link or list each combination, for example `/en/posts/hello` and `/ro/posts/salut`.

## Rendering and rebuilds

Zidren applies layouts, page metadata, scoped styles, translations and responsive image generation. Files from `public/` keep their URLs. Server-rendered pages without [islands](/docs/components.md#islands-and-deferred-javascript) or navigation hints need no Zidren browser runtime. Hybrid and client pages retain local interactivity. Links use full page loads on a static host. Query values are empty at build time and cannot change the exported HTML per request.

Use the executable build for Rust loaders, APIs, middleware, authentication, server actions, workers or schedules. Browser requests still need a reachable endpoint. Static files are public, so keep private data out of pages and assets.

A successful rebuild replaces the generated directory and removes stale pages. Keep manually managed files outside `dist/static/`. If rendering fails or a public file collides with an output page, the previous export stays in place.

Before publishing, check the [canonical URLs and sitemap](/docs/seo.md#verify-the-output). Include the deployment subdirectory in `seo.site_url` when hosting a project on GitHub Pages.
