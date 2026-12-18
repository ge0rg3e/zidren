# Vercel

Choose where to build your application. All commands below start in the directory containing `zidren.toml`.

| Workflow | Who builds the app | What publishes it |
| --- | --- | --- |
| [GitHub Actions](#deploy-directly-from-github-actions) | A GitHub Linux runner | Run **Deploy to Cloud** for preview or production |
| [Vercel Git import](#import-a-git-repository-into-vercel) | Vercel | Push to a connected branch |
| [Local prebuild](#prebuild-locally-and-reuse-the-rust-backend) | Your machine or CI runner | Run `vercel deploy --prebuilt` |

Choose GitHub Actions to keep Rust compilation off Vercel. Vercel still runs the deployed function for API requests and dynamic pages. Check the [serverless feature table](/docs/serverless.md#what-changes-on-serverless) before choosing a target.

## Deploy directly from GitHub Actions

### 1. Prepare the project

Create or select a Vercel project. You can leave its Git integration disconnected. In your Zidren project, run

```sh
zidren deploy --target vercel --init --prebuilt
```

Commit the application sources and both generated files to the default branch.

| File | Purpose |
| --- | --- |
| `.github/workflows/zidren-vercel.yml` | Adds a manually triggered workflow using [Zidren Deploy Action](https://github.com/zidren-lab/deploy-action) |
| `vercel.json` | Sets `git.deploymentEnabled` to `false` so a push cannot start a second Vercel build |

The initializer expects a fresh configuration. Keep `app/`, `zidren.toml`, source assets and your lockfiles in Git. Leave `dist/`, `.zidren/`, `target/`, `.vercel/` and secrets out of Git. The runner generates the HTML and browser runtime from your pages. You do not need to export HTML into the repository.

### 2. Configure credentials

In GitHub, open **Settings → Secrets and variables → Actions** and add three repository secrets. You can also use GitHub environments named `preview` and `production` for separate credentials and approval rules.

| Secret | Where to get the value |
| --- | --- |
| `VERCEL_TOKEN` | Create an access token in Vercel with access to the project |
| `VERCEL_ORG_ID` | The ID of the team or account that owns the project |
| `VERCEL_PROJECT_ID` | The project ID in Vercel project settings |

You can also run `npx vercel link` locally and select the existing project. Read `orgId` and `projectId` from `.vercel/project.json`. The action takes these IDs from the secrets you supply, even when Git is disconnected.

Configure runtime secrets in the matching Vercel environment. Keep them out of templates, public assets and build logs. The upload step receives the Vercel credentials. The build does not pull application secrets from Vercel.

### 3. Publish a preview

1. Open **Actions → Deploy to Cloud → Run workflow** on GitHub.
2. Select a trusted branch or tag. Choose `preview`, the default target, then run the workflow.
3. Open the deployment link in GitHub Environments. If Vercel prompts for access, sign in with an authorized account.
4. To publish to the production domain, run the workflow with `production` and the tested ref.

A push alone does not publish this workflow. The generated concurrency group cancels a running deployment when another starts. For a brand new Vercel project, check its initial production assignment before sharing the URL.

## What gets built

The generated workflow pins the action to a commit and sets `zidren-version` to the CLI version that created it. For example, Zidren 0.4.8 writes `zidren-version: '0.4.8'`. Check this input in the committed workflow. Running `zidren upgrade --cli` on your computer leaves the workflow and any custom Cargo dependencies unchanged.

The runner restores the CLI from cache or downloads the matching Linux x64 binary from [GitHub Releases](https://github.com/zidren-lab/zidren/releases) and verifies SHA-256. A missing binary or mismatched checksum stops installation. The CLI generates the application. Cargo still compiles the application's Rust function on the first build. Generated Rust exports include the Zidren libraries they use as local source dependencies.

The runner renders the frontend, prepares the Rust function if needed and uploads only [Vercel Build Output](https://vercel.com/docs/build-output-api/configuration) with `vercel deploy --prebuilt`.

| Path inside `.vercel/output/` | Contents |
| --- | --- |
| `static/` | HTML, browser JavaScript, styles and public assets |
| `config.json` | Rules for APIs, static files, dynamic pages and errors |
| `functions/api.func/executable` | Linux x64 Rust executable, when a function is needed |
| `functions/api.func/.vc-config.json` | Runtime details for Vercel |
| `functions/api.func/zidren-templates.json` | Private page instructions, layouts, translations and styles loaded once per function instance |

Keep the template bundle inside the function. Anything rendered into a response is visible to the visitor.

## When Rust recompiles

Check **Deploy to Vercel** in the GitHub Actions log. The action stores three separate caches.

| Cache | Work skipped on a hit |
| --- | --- |
| Zidren CLI | Downloading the verified CLI again |
| Rust executable | Running Cargo. Look for `Reused cached Rust function.` |
| Cargo build files | Rebuilding unchanged dependencies when the executable needs to change |

For an existing Rust function, these results assume a matching executable cache, the same CLI version and no other changes in the commit.

| Change | Rust compilation |
| --- | --- |
| HTML text or Markdown | No |
| CSS or public assets | No |
| Zidren component or layout | No |
| Dynamic page template | No |
| New UI route with an existing Rust renderer | No. Zidren updates the routes and page data |
| `api.rs` or other Rust source | Yes |
| Cargo dependencies or lockfile | Yes |

For a source project, the action excludes `app/**/*.zidren`, CSS, Markdown and HTML under `app/`, the `static/` and `public/` directories, `vercel.json` and generated page data from the executable key. Other tracked files count toward the key. Even a README or workflow edit can change the executable key. A static-only site needs no function. Adding its first dynamic route or Rust API requires an initial build. A different CLI version, toolchain, changed backend inputs or an unavailable cache can also trigger a build. Cargo may still reuse dependencies. GitHub runner minutes, cache storage and Vercel runtime usage are separate costs.

Keep Rust build inputs outside frontend-only files such as `app/**/*.zidren`, CSS, Markdown and public assets. A Rust `include_str!` that reads one of these files would make it a backend dependency invisible to the action's cache key.

To measure a cold build, use a fresh test repository or remove its Zidren caches under **Actions → Caches**. Check the log for misses on all three keys. Compare the Cargo `Finished` line with the full workflow duration. Run the same commit again to measure reuse. Deleting a shared cache affects other builds.

## Custom Rust backend

The generated Rust adapter handles public pages and stateless JSON routes. If you already maintain a Vercel Rust function that runs Zidren Auth, ORM or Mail, set `custom-backend` in the deploy step's `with` block and keep a single `zidren-version` entry. Keep the token, project, organization and target inputs.

```yaml
custom-backend: 'true'
zidren-version: '0.4.8'
```

This mode requires a root `Cargo.toml`, `api/index.rs`, `vercel.json`, `zidren.toml` and your application sources. Commit `Cargo.lock` and keep the root `public/` path free. The action renders pages into that directory, copies assets from `static/` and builds your entry point. Your manifest controls the Rust dependencies. Use the same Git tag or commit for all Zidren dependencies in a custom manifest. For example, the following dependency points to the source used by the 0.4.8 CLI.

```toml
[dependencies]
zidren-actions = { git = "https://github.com/zidren-lab/zidren.git", tag = "v0.4.8" }
```

Cargo resolves the source revision into `Cargo.lock`. The GitHub Release provides the CLI binary. The runner compiles the application's own Rust code and its dependencies when needed.

Your function must implement its own service setup, request routing and access checks. For dynamic pages, the action supplies the Rust renderer path in `ZIDREN_VERCEL_PAGES` at build time. Your entry point must include the renderer and call it for page requests. The flag alone does not connect native handlers or enable authentication. For automatic native routing and services, use a native server or Docker.

### Database and GitHub sign-in

1. Set `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE=orm` in the intended [Vercel environment](https://vercel.com/docs/environment-variables). Use separate credentials and databases for preview and production. Keep secrets in the runtime environment.
2. Apply the [identity and application schema](/docs/orm.md#unified-storage) to that database from a trusted process. A custom function needs its own migration entry point. Publishing a prebuilt function does not initialize tables.
3. For a backend using the Zidren session API, set `ZIDREN_HTTPS=1`, `ZIDREN_AUTH_API=session`, `ZIDREN_AUTH_PROVIDERS=github` and both [GitHub credentials](/docs/authentication/github.md). Use `ZIDREN_GITHUB_CLIENT_ID` and `ZIDREN_GITHUB_CLIENT_SECRET` for the OAuth app. Set `ZIDREN_AUTH_URL` to the exact public origin, for example `https://app.example.com`. Register `https://app.example.com/_zidren/auth/github/callback` with GitHub.
4. Redeploy after editing runtime variables. Open the configured origin and test sign-in separately from the public routes. A successful public GET can run without accessing the database.

## API latency and caching

Place the [function region](https://vercel.com/docs/functions/configuring-functions/region) close to the database for session and ORM requests. A function close to the browser can still spend most of its time waiting for a distant database. Compare repeated requests over the same connection. Separate the first invocation from subsequent requests.

Build caches speed up deployment. They have no effect on HTTP responses. The generated Rust API sends `Cache-Control: no-store` on successful responses. A custom function can opt into [Vercel CDN caching](https://vercel.com/docs/caching/cache-control-headers) for a public, session-independent response. For example, these response headers let Vercel reuse a successful public GET for five minutes while browsers revalidate.

```http
Cache-Control: public, max-age=0, must-revalidate
Vercel-CDN-Cache-Control: public, s-maxage=300
```

Apply these headers only to explicitly public routes with identical responses for all visitors at that URL. Keep sessions, CSRF tokens, user data, writes and errors out of shared caches. Inspect `x-vercel-cache` on repeated requests. A `HIT` measures delivery from cache. To time Rust code, instrument the function with `Server-Timing` and inspect a request that actually ran the function.

## Dynamic pages

Save this as `app/routes/user/[id]/page.zidren`.

```html
<h1>User {params.id}</h1>
<p>Selected tab: {query.tab}</p>
```

Deploy once and visit `/user/42?tab=activity` and `/user/123?tab=posts`. The Rust adapter matches the path and renders the page with the current parameters, query, layouts and components. No `api.rs` or list of IDs is required. The ID is URL input. Check record existence and access permissions in an authenticated backend before returning private data.

To prerender selected URLs, put this setting before the first table in `zidren.toml`.

```toml
static.paths = ["/user/42"]
```

In a prebuilt deployment, existing static files take priority over the dynamic page fallback. Now `/user/42` serves shared HTML generated without request query values. A new ID such as `/user/999` still renders on demand. Leave query-dependent pages out of prerendering and check which paths rendered links discover.

Dynamic pages handle `GET` and `HEAD`. Rust JSON endpoints stay under `/api`. The adapter does not execute `server.rs` loaders, middleware or protected native page routes. See the [API example](/docs/serverless.md#rust-api).

## Import a Git repository into Vercel

Use this option for automatic builds on Vercel. Add your pages and Rust handlers first, then run

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with the application. For Rust functions include the generated `Cargo.toml` and `api/index.rs`.
2. In Vercel, choose **Add New → Project** and import the repository.
3. Set **Root Directory** to the directory containing `zidren.toml`. Choose **Other** for **Framework Preset** and leave command overrides disabled.
4. Configure environment variables and click **Deploy**.

The generated install command downloads the matching Linux CLI and verifies its checksum. Static projects publish `dist/static/`. Rust projects publish `dist/vercel/public/` and compile a function on Vercel. The GitHub Actions cache does not apply to this workflow.

### If the first deployment doesn't start

If **Deployments** is empty after import, open the **⋯** menu beside the heading and choose **Create Deployment**. Enter the production branch, usually `main`, and confirm. See [manual deployments by branch or commit](https://vercel.com/changelog/manually-create-deployments-by-commit-or-branch-in-the-dashboard).

## Prebuild locally and reuse the Rust backend

For Rust functions, install the Linux x64 target once.

```sh
rustup target add x86_64-unknown-linux-musl
```

Linux x64 also needs a musl C compiler such as `musl-tools` on Ubuntu. On other hosts install Zig on your PATH and run `cargo install cargo-zigbuild --locked`. Static-only sites can skip the Rust target setup.

```sh
zidren deploy --target vercel --prebuilt
cd dist/vercel-prebuilt
npx vercel deploy --prebuilt
```

The Zidren command prepares the package locally. The Vercel command publishes a preview. Link the existing project when prompted. Add `--prod` to the last command to publish to production.

Retain `.zidren/vercel-build/` for a source project or `target/zidren-vercel/` for a standalone Rust export. Cargo checks the inputs and can reuse the executable. Rust builds use two jobs by default. Set `CARGO_BUILD_JOBS=1` to limit parallel work. Share build caches only between trusted builds with compatible toolchains.

## Publish a local package

To let Vercel compile your package, or when using the optional JavaScript adapter, run

```sh
zidren deploy --target vercel
cd dist/vercel
npx vercel dev
```

Stop the local server and run `npx vercel deploy` for a preview or `npx vercel deploy --prod` for production. The package can contain Rust source and private templates. Publish through the provider CLI and keep only public assets in `public/`.

## Verify the deployment

1. Visit a static page, then open a dynamic URL directly in a new tab. Use an ID absent from the prerendered paths.
2. If you added the example API, open `/api/hello?name=Ada`. Check for a JSON response and the expected greeting.
3. Edit a dynamic template and run the same workflow again. Look for `Reused cached Rust function.` in the build log and check the new text at the same URL.

| Symptom | What to check |
| --- | --- |
| A push creates no deployment | The generated GitHub workflow runs manually. Use **Run workflow**. For Vercel Git import, check the project's **Deployments** tab |
| The CLI download fails | Check that the selected release includes the Linux x64 musl binary and its matching SHA-256 file |
| A new ID returns 404 | Check the route directory, the generated rules in `config.json` and whether the Rust function was included |
| A page ignores the query string | Look for a matching prerendered file in `static/`. Its HTML is shared across requests |
| The function reports a missing page bundle | Check that `zidren-templates.json` was packaged with the executable and that both use a compatible format |
| A UI edit triggers Cargo | Check the cache result, selected CLI, lockfile, toolchain and other tracked files in the same commit |
| The build cannot find a Zidren crate on crates.io | In a custom manifest, check each Git or local path dependency. For a generated export, keep its bundled crate directories |
| Public routes work but sign-in fails | Check the deployment environment, database schema, session endpoints and OAuth origin. Preview and production can have different settings |
| GitHub redirects to an old preview | Check `ZIDREN_AUTH_URL` and the registered callback URL, then redeploy the affected environment |

## Restore a local package

From the application root, use `zidren deploy --target vercel --prebuilt --rollback` for Build Output or `zidren deploy --target vercel --rollback` for a source package. Each command swaps the last two local exports. Publish the restored package separately to change the live deployment.
