# Deployment

## Build and run

Run `zidren build` inside the project. Deploy `dist/zidren-app` (Windows uses `dist/zidren-app.exe`) to a compatible system. Apps with database support use a persistent SQLite file by default. Set an absolute `ZIDREN_DB` path for local storage or choose [unified storage](/docs/orm.md#unified-storage) with a remote database. Keep secrets and databases outside `public/`.

```sh
zidren check
zidren build
./dist/zidren-app migrate
./dist/zidren-app db-check
./dist/zidren-app
```

Skip both database commands for static projects and [HTTP-only builds](/docs/cache.md#automatic-selection) with memory or Redis. For a remote database set `ZIDREN_DATABASE_URL` in the environment for migration, checks and serving. The application reads credentials at startup. See [configuration](/docs/configuration.md).

## Static site generation

Run `zidren build --static` to generate HTML and assets in `dist/static/`. A static file host can serve the result without a Zidren process or a Rust toolchain. Try it with a new minimal project.

```sh
zidren new handbook
cd handbook
zidren build --static
zidren preview --port 8080
```

Open [the guide](http://127.0.0.1:8080/guide/start/). Zidren writes the homepage to `index.html`, nested pages to directories such as `guide/start/index.html`, and a custom `app/routes/404.zidren` to `404.html`. Publish the contents of `dist/static/` at the site root. Enable directory indexes and configure the host to serve `404.html` for missing URLs. Use root-relative links for consistent behavior with trailing slashes.

### Dynamic paths

With the [development build](/docs/installation.md#development-build), Zidren follows rendered links that start with `/` to discover dynamic pages. For example, an index linking to `/posts/hello` and `/posts/news` generates both pages for `app/routes/posts/[slug]/page.zidren`. Links from layouts, Markdown and rendered loops work too. The build skips external links, ignores queries and fragments, and visits each URL once. Discovery stops with an error above 10,000 discovered pages or 64 levels.

Use `static.paths` for pages reachable only through client-side code or to restrict a route to specific URLs. An explicit list takes precedence for that route pattern. Other patterns can still be discovered automatically.

```toml
static.paths = ["/guide/start", "/guide/components", "/guide/routing", "/guide/cli"]
```

Put this key before any TOML table headers. Use decoded paths without query strings, fragments, trailing slashes or route group names. Each dynamic route needs at least one linked, prerendered or listed URL. A route whose only parameter is `[locale]` expands automatically for every installed dictionary. For `/[locale]/posts/[slug]`, link or list each combination, for example `/en/posts/hello` and `/ro/posts/salut`.

### Rendering and rebuilds

Zidren applies layouts, page metadata, scoped styles, translations and responsive image generation. Files from `public/` keep their URLs. Server-rendered pages without [islands](/docs/components.md#islands-and-deferred-javascript) or navigation hints need no Zidren browser runtime. Hybrid and client pages retain local interactivity. Links use full page loads on a static host. Query values are empty at build time and cannot change the exported HTML per request.

Use the executable build for Rust loaders, APIs, middleware, authentication, server actions, workers or schedules. Browser requests still need a reachable endpoint. Static files are public, so keep private data out of pages and assets.

A successful rebuild replaces the generated directory and removes stale pages. Keep manually managed files outside `dist/static/`. If rendering fails or a public file collides with an output page, the previous export stays in place.

Before publishing, check the [canonical URLs and sitemap](/docs/seo.md#verify-the-output). Include the deployment subdirectory in `seo.site_url` when hosting a project on GitHub Pages.

## Route code splitting

Static exports select runtime features for each route, including its layouts, components and slots. Routes with identical JavaScript share the same content-hashed file. Client-routed server applications keep one shared runtime. Use [zidren analyze](/docs/cli.md#preview-and-analyze-a-build) to inspect the generated files.

## Prerendering and regeneration

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build). For hybrid rendering with incremental static regeneration (ISR), add this table to `zidren.toml` and run `zidren build`.

```toml
[hybrid]
paths = ["/prices"]
revalidate = 60
data = { "/prices" = "feeds/prices.json" }
```

Set `<zidren:options render="server" />` in `app/routes/prices/page.zidren` and create the data file before building.

The standalone build embeds HTML for the selected public paths. Other routes still use their normal request handlers. This setting is independent of the `hybrid` rendering mode for browser interactivity. Choose pages without loaders, enhanced actions, authentication or client-side state. Never include private data in a prerendered page.

For `feeds/prices.json` containing `{"amount": 12}`, use `<p>{data.amount}</p>` in the pricing template. Keep that JSON file at the same relative path under the server's working directory for updates. On the first request after the interval in seconds, Zidren renders the page again from the current file. Requests to that page share the result. A failed refresh retains the last valid HTML. Inspect `X-Zidren-Cache` for `hit`, `regenerated` or `stale`. The default interval of zero preserves the build snapshot. The refreshed cache lives in each server process. A static file host needs a new build to publish changes.

## Workers

With memory, one server process owns the cache, jobs and schedule timing. Restarting clears all three. For shared queues with Redis or SQL, run `./dist/zidren-app worker` as a separate process alongside the web server. Configure both processes with the [same settings](/docs/cache.md#worker-behavior-and-limits). Apps that keep accounts in SQL and jobs in Redis still need the SQL migration.

## Environment and storage

- Development applies local SQLite migrations at startup. The default file is `.zidren/app.sqlite3`. Apply remote migrations explicitly with `zidren db migrate`. [ORM migrations](/docs/orm.md#migrations) have their own directory and history.
- Use numbered SQL files in `database/migrations`. Zidren applies them in filename order, records checksums and rejects changes to applied files. Add a new migration to change a deployed schema. Back up the database before applying changes.
- The standalone server uses `HOST` and `PORT`. The default host is loopback. Keep development local. For a full-stack deployment behind a trusted HTTPS proxy, configure TLS termination and set `ZIDREN_HTTPS=1` for secure, host-only cookies. This environment setting does not configure TLS.
- Run the production executable with `migrate` before starting it on a new database or deploying new migrations. Use the same storage settings for both commands. In unified mode supply both `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE=orm`. Provision the same `ZIDREN_2FA_KEY` on all servers using two-factor authentication.
- Treat templates, Rust handlers and migration SQL as trusted application source. Never expose the development server or build untrusted projects.

## Production assets

`zidren build` minifies the runtime and component styles, compacts template indentation and optimizes JavaScript and CSS in `public/`. With native navigation, static pages load no client runtime. Interactive pages load the bindings module or the version with form actions. With client navigation, hybrid and client pages share a cached module. Server-only pages skip the Zidren runtime. Each route includes styles from its own template, its layouts and their component dependencies. Identical stylesheets share a URL. Generated assets use content hashes and a one-year immutable cache. Component CSS with relative URLs stays inline to preserve the base path.

The executable serves precompressed static assets to clients that accept gzip when compression reduces the size. `zidren dev` keeps sources readable. The optimizers are part of the CLI and run at build time.

## Graceful shutdown

Zidren listens for Ctrl+C on Windows and for Ctrl+C or SIGTERM on Unix. The HTTP server stops accepting new connections, lets active requests finish and then closes the listener. This works with `docker stop`, systemd restarts and process supervisors.

Workers use the same signal handling. A job already being processed is allowed to finish before the worker exits. The idle polling delay is interruptible. Jobs that were not claimed remain queued in Redis or SQL and are available after the next worker starts. Memory queues are discarded when their process exits.

Account emails accepted before shutdown are drained before the process exits. New account emails are rejected once shutdown begins. Keep the supervisor's hard timeout longer than the longest expected request, job or SMTP connection.
