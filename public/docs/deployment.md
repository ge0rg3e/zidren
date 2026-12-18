# Deployment

Choose a target based on where the application runs and whether requests need a Rust server.

| Target | Command | Output |
| --- | --- | --- |
| [Docker](/docs/deployment/docker.md) | `zidren deploy --docker` | Linux build context in `dist/docker/` |
| [Native executable](/docs/deployment/native.md) | `zidren deploy` | `dist/zidren-app` or `dist/zidren-app.exe` |
| [Static hosting](/docs/deployment/static.md) | `zidren build --static` | Public HTML and assets in `dist/static/` |

## Serverless targets

| Target | Build location | Page rendering |
| --- | --- | --- |
| [Vercel via GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) | GitHub runner with a cached executable | Static files and Rust rendering on demand |
| [Vercel Git import](/docs/serverless/vercel.md#import-a-git-repository-into-vercel) | Vercel on connected pushes | Static files and Rust rendering on demand |

Use [local prebuilding](/docs/serverless/vercel.md#prebuild-locally-and-reuse-the-rust-backend) to prepare Vercel output on your own machine. Compare [feature support](/docs/serverless.md#what-changes-on-serverless) before choosing a provider.

## Build and run

Use Docker or a native executable for authentication, database access, server actions and background jobs. Run `zidren check` first. The [native guide](/docs/deployment/native.md) covers executable replacement and rollback. The [Docker guide](/docs/deployment/docker.md) covers image builds and persistent volumes.

## Static site generation

Publish the contents of `dist/static/` for public sites that run without a server. Follow the [static hosting guide](/docs/deployment/static.md) to preview the export and configure directory indexes.

### Dynamic paths

Zidren follows rendered links to discover dynamic pages. List additional URLs in [static.paths](/docs/deployment/static.md#dynamic-paths).

### Rendering and rebuilds

Rebuild after content changes. See [rendering and rebuilds](/docs/deployment/static.md#rendering-and-rebuilds) for browser interactivity and query values.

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
