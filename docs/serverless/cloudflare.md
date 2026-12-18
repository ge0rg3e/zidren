# Deploy to Cloudflare Workers

Review [serverless limitations](README.md#what-changes-on-serverless) first. This adapter packages static assets for Cloudflare Workers. Add the [optional API](README.md#optional-api) before packaging to serve requests under `/api` with a Worker.

## Build and preview

From the directory containing `zidren.toml`, run the following commands. Replace `my-site` with your Worker name.

```sh
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler dev --name my-site
```

Open the local URL printed by Wrangler. Check a nested page and a missing URL. If you added the example handler, visit `/api/hello` too.

The package contains `wrangler.toml` and the rendered site in `public/`. When the API is enabled, `worker.mjs` forwards `/api` and `/api/*` to your handler and uses the `ASSETS` binding for other paths. The handler receives Worker bindings as `env`. Configure secrets on Cloudflare.

## Publish

Stop the preview with Ctrl+C. From `dist/cloudflare/`, validate the package and then deploy it.

```sh
npx wrangler deploy --name my-site --dry-run
npx wrangler deploy --name my-site
```

## Restore a local package

Each export replaces `dist/cloudflare/`, including changes to the generated Wrangler configuration. Keep custom settings outside that directory. From the application root, run `zidren deploy --target cloudflare --rollback` to swap the two latest local packages. Run the publish commands again from the restored directory to update the Worker.
