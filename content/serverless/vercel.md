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

The action restores the CLI or downloads the selected Linux x64 binary from GitHub Releases and verifies its SHA-256 checksum. Use an action and CLI release that both support external page templates. The optional `zidren-version` input takes an exact version without a leading `v`. A missing binary or invalid checksum stops installation.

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

The action caches the CLI, Cargo build files and Rust executable separately. On an exact backend cache hit it skips Cargo and regenerates the UI, template bundle and routing rules. A warm cache with the same CLI and compatible build inputs gives the following behavior.

| Change | Rust compilation |
| --- | --- |
| HTML text or Markdown | No |
| CSS or public assets | No |
| Zidren component or layout | No |
| Dynamic page template | No |
| New UI route with an existing Rust renderer | No. Zidren updates the routes and page data |
| `api.rs` or other Rust source | Yes |
| Cargo dependencies or lockfile | Yes |

A static-only site needs no function. Adding its first dynamic route or Rust API requires an initial build. A different CLI version, toolchain, changed backend inputs or an unavailable cache can also trigger a build. Cargo may still reuse dependencies. GitHub runner minutes, cache storage and Vercel runtime usage are separate costs.

Keep Rust build inputs outside frontend-only files such as `app/**/*.zidren`, CSS, Markdown and public assets. A Rust `include_str!` that reads one of these files would make it a backend dependency invisible to the action's cache key.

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

## Restore a local package

From the application root, use `zidren deploy --target vercel --prebuilt --rollback` for Build Output or `zidren deploy --target vercel --rollback` for a source package. Each command swaps the last two local exports. Publish the restored package separately to change the live deployment.
