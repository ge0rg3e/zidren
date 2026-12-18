# Cloudflare

Zidren compiles [Rust API routes](/docs/serverless.md#rust-api) to WebAssembly and generates the Worker entry point. The first build uses rustup to install `wasm32-unknown-unknown` if needed. Review the [serverless limitations](/docs/serverless.md#what-changes-on-serverless) before deployment.

## Build and preview

From the directory containing `zidren.toml`, run the following commands. Replace `my-site` with your Worker name.

```sh
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler dev --name my-site
```

Open the local URL printed by Wrangler. Check a nested page and a missing URL. If you added the example handler, visit `/api/hello` too.

The package contains `wrangler.toml` and the rendered site in `public/`. When the API is enabled, `worker.mjs` forwards `/api` and `/api/*` to the compiled Rust module and uses the `ASSETS` binding for other paths. The JavaScript bridge handles the HTTP request and the Rust module handles routing and JSON validation.

## Publish

Stop the preview with Ctrl+C. From `dist/cloudflare/`, validate the package and then deploy it.

```sh
npx wrangler deploy --name my-site --dry-run
npx wrangler deploy --name my-site
```

## Restore a local package

Each export replaces `dist/cloudflare/`, including changes to the generated Wrangler configuration. Keep custom settings outside that directory. From the application root, run `zidren deploy --target cloudflare --rollback` to swap the two latest local packages. Run the publish commands again from the restored directory to update the Worker.
