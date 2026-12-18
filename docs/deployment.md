# Deployment

## Environment files

Zidren reads settings from the working directory at startup. From lowest to highest priority, the sources are:

1. `.env` for shared defaults.
2. `.env.development` for dev, check, test, database commands, workers, schedules and direct plugins, or `.env.production` for build, deploy and standalone executables.
3. `.env.local` for machine-specific overrides.
4. Variables already set by the shell or hosting platform.

```sh
ZIDREN_DB="./database/app.sqlite3"
ZIDREN_AUTH_URL="http://localhost:3000"
```

Restart after edits. Keep secrets out of version control and outside `public/`. Build hooks inherit the build environment. The executable reads files again when launched, so supply production settings on the host. Static hosting has no runtime environment loader.

## Build and run

Run `zidren deploy` inside the project to compile a release for the current machine and retain the previous executable in `dist/`. On Windows the new file is `dist/zidren-app.exe`. Stop any process locking the executable before replacement. Keep secrets and database files outside `public/`.

```sh
zidren check
zidren deploy
./dist/zidren-app migrate
./dist/zidren-app
```

Static projects and HTTP-only projects using memory or Redis do not need the database migration commands. Use the same storage settings for the web process and any standalone worker.

For a database app you can use `zidren deploy --migrate` to run migrations from the project directory before replacing the executable. Back up your database first. If compilation or migration fails, the current executable stays in place. Use `zidren deploy --rollback` to swap the current and previous executables. Check schema compatibility before rolling back. Rollback leaves the database unchanged. The separate `zidren build` command overwrites the current executable without saving a backup.

## Static site generation

Run `zidren build --static` to generate HTML and assets in `dist/static/`. A static file host can serve the result without a Zidren process or a Rust toolchain. Try it with a new minimal project.

```sh
zidren new handbook
cd handbook
zidren build --static
python -m http.server 8080 --bind 127.0.0.1 --directory dist/static
```

Open [the guide](http://127.0.0.1:8080/guide/start/). Zidren writes the homepage to `index.html`, nested pages to directories such as `guide/start/index.html`, and a custom `app/routes/404.zidren` to `404.html`. Publish the contents of `dist/static/` at the site root. Enable directory indexes and configure the host to serve `404.html` for missing URLs. Use root-relative links for consistent behavior with trailing slashes.

### Open HTML files directly

Set `static.relative_links = true` in `zidren.toml` to open a server-rendered export from disk or serve it under a project subdirectory. Zidren rewrites root-relative links to exported pages as relative paths ending in `index.html`. Images and inline CSS URLs follow the directory depth. For example, a link from `/docs` to `/about#team` becomes `../about/index.html#team`.

Use HTTP for JavaScript modules, API calls and other features that require a web origin. A host serving `404.html` at arbitrary missing URLs needs a base URL on that error page.

### Dynamic paths

Zidren follows rendered links that start with `/` to discover dynamic pages. For example, an index linking to `/posts/hello` and `/posts/news` generates both pages for `app/routes/posts/[slug]/page.zidren`. Links from layouts, Markdown and rendered loops work too. The build skips external links, ignores queries and fragments, and visits each URL once. Discovery stops with an error above 10,000 discovered pages or 64 levels.

Use `static.paths` for pages reachable only through client-side code or to restrict a route to specific URLs. An explicit list takes precedence for that route pattern. Other patterns can still be discovered automatically.

```toml
static.paths = ["/guide/start", "/guide/components", "/guide/routing", "/guide/cli"]
```

Put this key before any TOML table headers. Use decoded paths without query strings, fragments, trailing slashes or route group names. Each dynamic route needs at least one linked, prerendered or listed URL. A route whose only parameter is `[locale]` expands automatically for every installed dictionary. For `/[locale]/posts/[slug]`, link or list each combination, for example `/en/posts/hello` and `/ro/posts/salut`.

### Rendering and rebuilds

Zidren applies layouts, page metadata, scoped styles, translations and responsive image generation. Files from `public/` keep their URLs. Server-rendered pages need no Zidren browser runtime. Hybrid and client pages retain local interactivity. Links use full page loads on a static host. Query values are empty at build time and cannot change the exported HTML per request.

Use the executable build for Rust loaders, APIs, middleware, authentication, server actions, workers or schedules. Browser requests still need a reachable endpoint. Static files are public, so keep private data out of pages and assets.

A successful rebuild replaces the generated directory and removes stale pages. Keep manually managed files outside `dist/static/`. If rendering fails or a public file collides with an output page, the previous export stays in place.

## Serverless adapters

Choose a target at packaging time. Zidren renders pages using the static generation rules above, including `static.paths`, local interactivity and custom 404 pages. The CLI writes a standalone project locally. Run the provider command from the generated directory with your account credentials.

### Import a Git repository into Vercel

Run this once in the application directory, alongside `zidren.toml`. If you want the optional API below, create `app/serverless.mjs` first.

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with your application. For an API, include the generated `api/index.mjs` and your `app/serverless.mjs` too. Keep `dist/` out of Git.
2. In Vercel, choose **Add New → Project** and import the repository. Set **Root Directory** to the folder containing `zidren.toml`.
3. Choose **Other** for **Framework Preset**, leave command overrides disabled, add any environment variables and click **Deploy**.

Vercel builds each connected push from source. The generated configuration installs Rust and the matching Zidren CLI from crates.io, runs `zidren build --static` and publishes `dist/static`. Compiling the CLI can take several minutes. Update the version in `installCommand` when upgrading Zidren. The initializer checks static compatibility locally and refuses to replace existing configuration or API files.

### Publish a local package

For a Vercel preview, run

```sh
zidren deploy --target vercel
cd dist/vercel
npx vercel deploy
```

Select your existing project when prompted. Add `--prod` to the Vercel command to publish to production. For Cloudflare Workers with static assets, start from the Zidren project root and replace `my-site` with your Worker name.

```sh
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler deploy --name my-site
```

### Optional API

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

The handler receives a Web Request and returns a Response. Set secrets on the provider. Vercel passes `process.env` and Cloudflare passes the Worker bindings. Zidren copies only this module outside `public/`. Use Web APIs and bundle dependencies into the module beforehand. Test the generated project with `npx vercel dev` or `npx wrangler dev --name my-site`. The native Zidren dev server does not run this module.

Pages are public and rendered at build time. The adapters reject Rust loaders, APIs, middleware, authentication, server actions, realtime bindings, scheduled tasks and jobs. Use native or Docker deployment for these features. Store persistent API data in an external service.

Each successful export replaces the target directory, including local CLI settings. Keep configuration outside it. Run `zidren deploy --target cloudflare --rollback` or `zidren deploy --target vercel --rollback` to swap the two latest local packages, then publish again to update the remote deployment.

## Docker

`zidren deploy --docker` generates `dist/docker/` with a Dockerfile, a locked Cargo workspace, Rust source from `app/` and embedded application assets. Cargo resolves dependencies during export. The build context contains private source code. Review it before sharing and supply secrets at runtime. If your Rust code uses `include_str!` or `include_bytes!` with extra files, add them to the context before building.

Build from the generated directory even if an older Dockerfile exists at the project root. For a static app configured on port 3000 run

```sh
zidren deploy --docker
docker build -t my-app:v1 dist/docker
docker run --rm -p 127.0.0.1:3000:3000 my-app:v1
```

Alternatively, `zidren deploy --image my-app:v1` exports and builds the image using the local Docker daemon. The Linux builder compiles the app inside Docker even when you export from Windows. The runtime uses UID 10001 and works in `/data`. Mount writable persistent storage there for local SQLite and uploads. For a full-stack SQLite app behind a trusted HTTPS reverse proxy use the same volume for migrations and the server

```sh
docker run --rm -v my-data:/data my-app:v1 migrate
docker run --rm -v my-data:/data -e ZIDREN_HTTPS=1 -p 127.0.0.1:3000:3000 my-app:v1
```

Configure TLS at your proxy before setting `ZIDREN_HTTPS=1`. Adjust the container port to match `zidren.toml` or set `PORT` at runtime. `zidren deploy --docker --rollback` restores the previous build context. Rebuild or run the previous image tag separately. Publishing images, transferring releases and restarting services remain separate steps.

## Graceful shutdown

Zidren listens for Ctrl+C on Windows and for Ctrl+C or SIGTERM on Unix. The HTTP server stops accepting new connections, lets active requests finish and then closes the listener. This makes `docker stop`, systemd restarts and process supervisors safe for normal deployments.

Workers use the same signal handling. A job already being processed is allowed to finish before the worker exits. The wait between polls is interruptible, so an idle worker does not add an extra delay. Jobs that were not claimed remain queued in Redis or SQL and are available after the next worker starts. Memory queues are discarded when their process exits.

Account emails accepted before shutdown are drained before the process exits. New account emails are rejected once shutdown begins. SMTP messages sent by an application handler are synchronous and finish with their active request.

Do not use force-kill signals for routine deploys. If a supervisor has a hard timeout, set it longer than the longest expected request or job so the process can complete its work.

## Workers

For Redis or SQL queues, run `./dist/zidren-app worker` beside the web server. With memory state, the worker runs in the web process and all queued work is lost when that process exits. See [jobs](jobs.md) and [cache](cache.md) for driver configuration and delivery guarantees.
