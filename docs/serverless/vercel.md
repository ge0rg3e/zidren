# Vercel

Zidren packages [Rust API routes](README.md#rust-api) as a native Vercel Function using `vercel_runtime`. Review the [serverless limitations](README.md#what-changes-on-serverless) before deployment.

## Dynamic pages

With the Rust adapter, save this page as `app/routes/user/[id]/page.zidren`.

```html
<h1>User {params.id}</h1>
```

Deploy once and open `/user/42` or `/user/123`. The function renders new IDs at request time with the normal layouts, styles and bindings. You can still prerender frequently visited URLs with `static.paths`. In a prebuilt deployment, existing static files take priority over the Rust fallback.

The parameter comes from the URL. It does not establish that a user exists or authorize access to private data. Use an authenticated API for those checks. This adapter does not run `server.rs` loaders or middleware. The JavaScript adapter and static-only builds still need concrete URLs.

With the prebuilt action, a deploy regenerates HTML, the private template bundle and route rules. The Rust function loads the bundle once per instance. Changing text, CSS, components, dynamic templates or UI routes reuses an existing cached executable. The first function build, a cache miss, changes to Rust handlers or changes to Cargo dependencies require compilation. A static-only site needs its first function when you add a dynamic route.

Keep `zidren-templates.json` inside the function package and outside `public/`. Use the matching CLI and action versions. For an existing Git import, refresh the generated Rust entry point, dependencies and rewrites before using dynamic pages. CLI 0.4.6 from crates.io predates this feature.

## Deploy directly from GitHub Actions

Use [zidren-lab/deploy-action@v1](https://github.com/zidren-lab/deploy-action) to build on GitHub and upload only `.vercel/output` with [Vercel's prebuilt deployment command](https://vercel.com/docs/cli/deploy#prebuilt). The repository can stay disconnected from Vercel Git. Production and preview deployments use the same source branch.

Generate the workflow from the repository root with `zidren deploy --target vercel --init --prebuilt`. Commit `.github/workflows/zidren-vercel.yml` and `vercel.json`. If you have the published CLI 0.4.6 or the older branch-based workflow, copy the [workflow example](https://github.com/zidren-lab/deploy-action#workflow) instead. Preserve `git.deploymentEnabled=false` in your project configuration. The previous `ZIDREN_VERCEL_ENABLED` variable is unused.

1. Choose an existing Vercel project. Keep database, GitHub OAuth and SMTP credentials in the corresponding Vercel runtime environment.
2. In GitHub **Settings → Secrets and variables → Actions**, add the three repository secrets below. Alternatively, add them to the GitHub environments named `preview` and `production` and configure approval rules.
3. Open **Actions → Deploy to Cloud → Run workflow** and select a trusted ref and a target. Preview is the default. Choose production explicitly to publish to the production domain. Vercel may promote the first deployment of a brand new project to production.
4. Open the deployment URL shown in GitHub Environments. A push alone does not run this workflow.

| GitHub secret | Value |
| --- | --- |
| `VERCEL_TOKEN` | Vercel token authorized for this project |
| `VERCEL_ORG_ID` | Team or account ID that owns the project |
| `VERCEL_PROJECT_ID` | Existing Vercel project ID |

GitHub Actions uses runner minutes and caches the CLI, Cargo files and exported backend. On a standalone export, changes confined to `public/` can reuse the function without invoking Cargo. Keep Rust build inputs outside `public/`. Vercel still charges applicable runtime usage. Disable automatic Git builds to avoid duplicate deployments.

## Import a Git repository into Vercel

Run this once in the application directory, alongside `zidren.toml`. Add your Rust routes before initialization.

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with your application. For Rust APIs, include the generated `Cargo.toml`, `api/index.rs` and your route files. Keep `dist/` out of Git.
2. In Vercel, choose **Add New → Project** and import the repository. Set **Root Directory** to the folder containing `zidren.toml`.
3. Choose **Other** for **Framework Preset**, leave command overrides disabled, add any environment variables and click **Deploy**.

Vercel builds each connected push from source. The generated configuration downloads the matching Linux x64 CLI from GitHub Releases and checks its SHA-256 checksum. Use a release with binary assets. Existing projects keep their previous install command until you update `vercel.json`. For Rust routes Vercel still compiles the function and Zidren runs `zidren deploy --target vercel` to publish `dist/vercel/public`. Static projects use `zidren build --static` and `dist/static`. The initializer checks static compatibility locally and refuses to replace existing configuration or API files.

The Git build requires a published CLI with the serverless adapter. For a development checkout ahead of the published CLI, use the local package below.

### If the first deployment doesn't start

If the **Deployments** tab is empty after you import the project and click **Deploy**, [start the first deployment manually](https://vercel.com/changelog/manually-create-deployments-by-commit-or-branch-in-the-dashboard).

1. Open the project in Vercel and select **Deployments**.
2. Open the **⋯** menu next to the **Deployments** heading and select **Create Deployment**.
3. Enter your production branch name (usually `main`) and click **Create Deployment**.

## Prebuild locally and reuse the Rust backend

Use this workflow for repeated deployments from a development machine or a CI runner with persistent storage. It prepares [Vercel Build Output](https://vercel.com/docs/build-output-api/configuration) locally. Vercel receives the executable and public assets when you [deploy the prebuilt output](https://vercel.com/docs/cli/build).

For static sites, skip the Rust target setup. For Rust routes, install the Linux x64 target once with the project's Rust toolchain.

```sh
rustup target add x86_64-unknown-linux-musl
```

Use a Linux x64 runner with a musl C compiler (for example `musl-tools` on Ubuntu). On other hosts, install Zig on your PATH and run `cargo install cargo-zigbuild --locked` once. The JavaScript adapter uses the regular deployment workflow below.

Run this in the Zidren application directory or a standalone Rust export with its original `vercel.json`.

```sh
zidren deploy --target vercel --prebuilt
```

The command only prepares `dist/vercel-prebuilt/.vercel/output`. To publish a preview, run the following from the application root. Select the existing project on the first run. Add `--prod` to the last command for production.

```sh
cd dist/vercel-prebuilt
npx vercel deploy --prebuilt
```

The first Rust build compiles the application's own handlers and dependencies. Later builds regenerate the static files. Cargo checks the backend inputs and reuses the release executable for frontend-only edits. A changed handler, toolchain or dependency can trigger recompilation. Set `CARGO_BUILD_JOBS=1` to reduce parallel work further. The default is two jobs.

| Project | Cache to retain between builds |
| --- | --- |
| Zidren source project | `.zidren/vercel-build/` |
| Standalone Rust export | `target/zidren-vercel/` |

Keep caches private to trusted builds with the same OS, architecture and Rust toolchain. Do not commit the cache or deployment output. The package keeps the Vercel project link between builds. Restore the previous local package with `zidren deploy --target vercel --prebuilt --rollback`.

Prebuilding changes where compilation happens. It does not reduce the CPU time spent handling requests or change [serverless feature support](README.md#what-changes-on-serverless). If your project also has Git deployments enabled, pushes can still trigger separate Vercel builds. Use a single publishing workflow to avoid duplicate builds.

## Publish a local package

For a Vercel preview, run

```sh
zidren deploy --target vercel
cd dist/vercel
npx vercel deploy
```

Select your existing project when prompted. Use `npx vercel dev` to test locally and `npx vercel deploy --prod` to publish to production. The package contains `public/`, `vercel.json` and, when enabled, Rust source files and a function in `api/index.rs`.

## Restore a local package

Each export replaces `dist/vercel/`, including local CLI settings. From the application root, run `zidren deploy --target vercel --rollback` to swap the two latest local packages. Publish the restored directory again to update Vercel. For a Git deployment, revert the relevant change in Git and push it.
