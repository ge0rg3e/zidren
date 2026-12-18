# Vercel

Zidren packages [Rust API routes](README.md#rust-api) as a native Vercel Function using `vercel_runtime`. Review the [serverless limitations](README.md#what-changes-on-serverless) before deployment.

## Use Vercel Git integration with GitHub Actions builds

Use this option to keep automatic production deployments and previews while compiling Rust on GitHub Actions. It supports a Zidren project or a standalone Zidren Rust export at the repository root. The CLI must include the combined `--init --prebuilt` option. The 0.4.6 release only supports these flags separately.

1. Run `zidren deploy --target vercel --init --prebuilt` at the repository root. For a source project with an existing `vercel.json`, back up the old config outside the project before switching. For a standalone export, keep its original rewrites.
2. Review and commit `vercel.json` and `.github/workflows/zidren-vercel.yml`. The [Git configuration](https://vercel.com/docs/project-configuration/git-configuration#git.deploymentenabled) disables automatic Vercel deployments of source branches. The workflow stays idle until you opt in.
3. In GitHub **Settings → Secrets and variables → Actions → Variables**, set the repository variable `ZIDREN_VERCEL_ENABLED` to `true`. Allow GitHub Actions to write the generated branches. Run **Actions → Zidren Vercel → Run workflow** on your default branch once. The initial Rust build can take several minutes and counts toward GitHub Actions usage.
4. Connect the repository to Vercel. Select **Other**, use the repository root and disable dashboard build and output overrides. Set [Production Branch](https://vercel.com/docs/git#production-branch) to `zidren-production`. If the import dialog requires a first build from source, skip it and create a deployment from `zidren-production` in the project dashboard. Add runtime environment variables in Vercel.

| Push | Branch consumed by Vercel |
| --- | --- |
| Repository default branch | `zidren-production` |
| Other branch, such as `feature/login` | `zidren-preview/feature/login` |

Reserve these generated branch names for the workflow. They contain public assets, a Vercel configuration and, when needed, the compiled Linux function. Keep secrets out of public files and compile-time constants. Git history retains previous binaries. The generated commit keeps the source author's identity, so [Vercel Git author checks](https://vercel.com/docs/git#commits-not-triggering-deployments) still apply. Previews and deployment checks attach to the generated commit.

GitHub Actions caches the CLI and Cargo build files. A standalone export can reuse the function directly when only `public/` changes. Keep backend inputs outside `public/`. A cache miss triggers a new build on GitHub. Unchanged output skips the Git update. Vercel still runs a short command to place the package in `.vercel/output`, and function requests still use Vercel resources. Set `ZIDREN_VERCEL_ENABLED` to `false` to stop future workflow builds.

## Import a Git repository into Vercel

Run this once in the application directory, alongside `zidren.toml`. Add your Rust routes before initialization.

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with your application. For Rust APIs, include the generated `Cargo.toml`, `api/index.rs` and your route files. Keep `dist/` out of Git.
2. In Vercel, choose **Add New → Project** and import the repository. Set **Root Directory** to the folder containing `zidren.toml`.
3. Choose **Other** for **Framework Preset**, leave command overrides disabled, add any environment variables and click **Deploy**.

Vercel builds each connected push from source. The generated configuration installs Rust and the matching Zidren CLI from crates.io. For Rust routes it runs `zidren deploy --target vercel` and publishes `dist/vercel/public`. Static projects use `zidren build --static` and `dist/static`. Compiling the CLI can take several minutes. Update the version in `installCommand` when upgrading Zidren. The initializer checks static compatibility locally and refuses to replace existing configuration or API files.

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
