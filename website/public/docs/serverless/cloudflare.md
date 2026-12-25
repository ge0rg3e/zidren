# Cloudflare Workers

The [Zidren deploy action](https://github.com/ge0rg3e/zidren/tree/main/actions/deploy) builds your app and deploys it to Cloudflare Workers. You can leave Cloudflare’s Git integration disconnected.

## Deploy directly from GitHub Actions

If you already deploy with Zidren, replace the deploy step’s `uses` line with the one below. Keep your existing inputs and secrets.

Create `.github/workflows/deploy.yml` in the repository containing `zidren.toml`.

```yaml
name: Deploy to Cloudflare
on:
  push:
    branches: [main]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: ge0rg3e/zidren/actions/deploy@809d4f61ddd952bae99d8a2df9488d2586f1b08d
        with:
          platform: cloudflare
          zidren-version: '0.5.3'
          cloudflare-worker-name: my-zidren-app
          cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

Replace `my-zidren-app` with your Worker name and commit the workflow to your default branch.

### Add GitHub secrets

Open **Settings → Secrets and variables → Actions** in your repository.

| Secret | Value |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | [Cloudflare API token](https://dash.cloudflare.com/profile/api-tokens) with Workers Scripts write access |
| `CLOUDFLARE_ACCOUNT_ID` | [Account ID](https://developers.cloudflare.com/fundamentals/account/find-account-and-zone-ids/) for the account that owns the Worker |

Choose **Start from scratch** and add **Account → Workers Scripts → Edit**. Under **Account Resources**, select **Include → Specific account** and choose your account.

### Run the workflow

1. Open **Actions → Deploy to Cloudflare → Run workflow**.
2. Select your branch and run the workflow.
3. Open the `workers.dev` URL in the deployment log.

Pushes to `main` also deploy automatically. Manual runs update the same Worker.

### Apply new environment variables

Open **Workers & Pages → your Worker → Settings → Variables and Secrets**. Add the variable or [secret](https://developers.cloudflare.com/workers/configuration/secrets/) and select **Deploy**.

Keep database URLs in Worker secrets. The two GitHub secrets above authorize the deployment.

## What gets built

The runner downloads the pinned Zidren CLI and runs `zidren deploy --target cloudflare`. Wrangler publishes the generated files from `dist/cloudflare/`. See [serverless limits](/docs/serverless.md#native-server-features).

### When Rust recompiles

Zidren prerenders public pages. Each fresh runner recompiles the WebAssembly Worker for dynamic routes and Rust APIs, including after UI changes.

## Dynamic pages

**Available in Zidren 0.5.3 and later.** The workflow above supports on-demand rendering for dynamic pages. `static.paths` is optional and only controls which URLs are prerendered ahead of time. Cloudflare serves those static files first and renders other dynamic URLs in the Worker.

Save this in `app/routes/user/[id]/page.zidren`.

```zidren
<h1>User {params.id}</h1>
<p>Selected tab: {query.tab}</p>
```

Open `/user/42?tab=activity`. The Worker renders the ID and query on request. New IDs work immediately.

For pages that do not depend on the query, set [static.paths](/docs/deployment/static.md#dynamic-paths) or link to a concrete URL. Cloudflare serves matching static files first.

## Dynamic API routes

Save this in `app/routes/api/user/[id]/api.rs`.

```rust
use zidren_actions::{Data, Error, HttpContext, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    let id = ctx.params.get("id").ok_or(Error::NotFound)?;
    let tab = ctx.query.get("tab").unwrap_or("profile");
    Ok(json!({ "id": id, "tab": tab }))
}
```

Open `/api/user/42?tab=activity`. The Worker reads the ID and query on each request. New API IDs work without redeploying.

### Connect Neon

Set `ZIDREN_DATABASE_URL` as a Worker secret using the connection string from **Neon → Connect**. For [email sign-in](/docs/authentication.md#email-auth-on-serverless), run `zidren db auth-schema` and apply the printed SQL in the Neon SQL Editor.

In private async handlers, use `let user = ctx.require_user().await?;` and pass `user.id` as a bound parameter to `ctx.sql()` so each query returns only that user’s records.

## API latency and caching

Cloudflare serves prerendered assets directly and renders dynamic pages in the Worker. Each Neon query adds a network request. Measure API latency with the deployed Worker and keep session data, private responses and CSRF tokens out of shared caches. The Workers Free plan currently includes 100,000 requests per day and 10 ms CPU time per request. Neon Free currently includes 100 CU-hours per project each month, 1 GB of database storage per project and 5 GB of egress per project. Check provider limits before using the demo for production traffic.
