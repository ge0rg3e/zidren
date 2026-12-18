# Vercel

Zidren packages [Rust API routes](/docs/serverless.md#rust-api) as a native Vercel Function using `vercel_runtime`. Review the [serverless limitations](/docs/serverless.md#what-changes-on-serverless) before deployment.

## Dynamic pages

With the Rust adapter, save this page as `app/routes/user/[id]/page.zidren`.

```html
<h1>User {params.id}</h1>
```

Deploy once and open `/user/42` or `/user/123`. The function renders new IDs at request time with the normal layouts, styles and bindings. You can still prerender frequently visited URLs with `static.paths`. In a prebuilt deployment, existing static files take priority over the Rust fallback.

The parameter comes from the URL. It does not establish that a user exists or authorize access to private data. Use an authenticated API for those checks. This adapter does not run `server.rs` loaders or middleware. The JavaScript adapter and static-only builds still need concrete URLs.

With the prebuilt action, a deploy regenerates HTML, the private template bundle and route rules. The Rust function loads the bundle once per instance. Changing text, CSS, components, dynamic templates or UI routes reuses an existing cached executable. The first function build, a cache miss, changes to Rust handlers or changes to Cargo dependencies require compilation. A static-only site needs its first function when you add a dynamic route.

Keep `zidren-templates.json` inside the function package and outside `public/`. Use the matching CLI and action versions. For an existing Git import, refresh the generated Rust entry point, dependencies and rewrites before using dynamic pages. CLI 0.4.6 from crates.io predates this feature.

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
