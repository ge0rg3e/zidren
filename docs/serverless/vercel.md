# Deploy to Vercel

Review [serverless limitations](README.md#what-changes-on-serverless) before choosing a deployment method. Vercel passes `process.env` to the [optional API](README.md#optional-api). Configure environment variables in the Vercel project.

## Import a Git repository into Vercel

Run this once in the application directory, alongside `zidren.toml`. If you want the optional API, create `app/serverless.mjs` first.

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with your application. For an API, include the generated `api/index.mjs` and your `app/serverless.mjs` too. Keep `dist/` out of Git.
2. In Vercel, choose **Add New → Project** and import the repository. Set **Root Directory** to the folder containing `zidren.toml`.
3. Choose **Other** for **Framework Preset**, leave command overrides disabled, add any environment variables and click **Deploy**.

Vercel builds each connected push from source. The generated configuration installs Rust and the matching Zidren CLI from crates.io, runs `zidren build --static` and publishes `dist/static`. Compiling the CLI can take several minutes. Update the version in `installCommand` when upgrading Zidren. The initializer checks static compatibility locally and refuses to replace existing configuration or API files.

## Publish a local package

For a Vercel preview, run

```sh
zidren deploy --target vercel
cd dist/vercel
npx vercel deploy
```

Select your existing project when prompted. Use `npx vercel dev` to test locally and `npx vercel deploy --prod` to publish to production. The package contains `public/`, `vercel.json` and, when enabled, a function in `api/index.mjs`.

## Restore a local package

Each export replaces `dist/vercel/`, including local CLI settings. From the application root, run `zidren deploy --target vercel --rollback` to swap the two latest local packages. Publish the restored directory again to update Vercel. For a Git deployment, revert the relevant change in Git and push it.
