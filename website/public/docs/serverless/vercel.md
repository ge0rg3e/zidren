# Vercel

The [Zidren deploy action](https://github.com/ge0rg3e/zidren/tree/main/actions/deploy) builds your app and sends the prebuilt output to Vercel. You can leave Vercel’s Git integration disconnected.

## Deploy directly from GitHub Actions

If you already deploy with Zidren, replace the deploy step’s `uses` line with the one below. Keep your existing inputs and secrets.

Create a Vercel project. In the repository containing `zidren.toml`, create `.github/workflows/deploy.yml`.

```yaml
name: Deploy to Vercel
on:
  push:
    branches: [main]
  workflow_dispatch:
    inputs:
      target:
        description: Vercel environment
        type: choice
        options: [preview, production]
        default: preview
permissions:
  contents: read
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: ge0rg3e/zidren/actions/deploy@809d4f61ddd952bae99d8a2df9488d2586f1b08d
        with:
          platform: vercel
          zidren-version: '0.5.3'
          target: ${{ inputs.target || 'preview' }}
          vercel-token: ${{ secrets.VERCEL_TOKEN }}
          vercel-org-id: ${{ secrets.VERCEL_ORG_ID }}
          vercel-project-id: ${{ secrets.VERCEL_PROJECT_ID }}
```

Commit the workflow to your default branch. Pushes to `main` create preview deployments. Choose `production` manually when you’re ready to publish.

### Add GitHub secrets

Open **Settings → Secrets and variables → Actions** in your repository.

| Secret | Value |
| --- | --- |
| `VERCEL_TOKEN` | Vercel access token |
| `VERCEL_ORG_ID` | Team or account ID |
| `VERCEL_PROJECT_ID` | Project ID |

To find both IDs, run `npx vercel link` and open `.vercel/project.json`.

### Run the workflow

1. Open **Actions → Deploy to Vercel → Run workflow**.
2. Select your branch and choose `preview`. Open the deployment link to test it.
3. Run the same commit with `production` to publish on your domain.

If you used `zidren deploy --target vercel --init --prebuilt`, run the generated **Deploy to Cloud** workflow manually instead of adding a second workflow.

### Apply new environment variables

Set runtime variables in Vercel for the intended environment. After saving, run the workflow again with the same branch and target. This creates a fresh deployment even if the Rust executable comes from the build cache. The dashboard can refuse **Redeploy** for prebuilt output.

Keep database URLs and OAuth credentials in the server environment. The three GitHub secrets above authorize the deployment. They do not initialize your database.

## What gets built

The runner downloads the pinned Zidren CLI, generates the UI and compiles Rust when needed. Vercel receives only `.vercel/output`. See [serverless limits](/docs/serverless.md#native-server-features).

### When Rust recompiles

| Change | Rust build |
| --- | --- |
| Text, CSS, components or dynamic templates | Reuses the cached executable |
| New UI route with an existing renderer | Reuses the cached executable |
| Rust code, Cargo dependencies or CLI version | Rebuilds the function |

A missing cache also triggers compilation. Look for `Reused cached Rust function.` in the workflow log.

## Dynamic pages

Save this in `app/routes/user/[id]/page.zidren`.

```zidren
<h1>User {params.id}</h1>
<p>Selected tab: {query.tab}</p>
```

Open `/user/42?tab=activity`. New IDs work without redeploying. Prerendered URLs take priority, so leave query-dependent pages out of `static.paths`.

## Custom Rust backend

For your own `Cargo.toml` and `api/index.rs`, set `custom-backend: 'true'` under the deploy step’s `with` block. Commit `Cargo.lock` and leave `public/` free for generated files. Your function handles routing and access checks.

### Database and GitHub sign-in

Configure [database access](/docs/orm.md#unified-storage) and [GitHub OAuth](/docs/authentication/github.md) separately for preview and production. Set `ZIDREN_AUTH_URL` to the public origin. For a custom backend using Zidren remote accounts, set `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE=orm`. Run the backend's migration command against the target database before deploying. See [PostgreSQL on Neon](/docs/orm.md#postgresql-on-neon) for direct and pooled URLs. The default generated adapter is stateless. Setting a database URL alone does not add native sessions or ORM support.

## API latency and caching

Run the function near your database. The build cache only speeds up deployment. Enable [CDN caching](https://vercel.com/docs/caching/cache-control-headers) only for public responses that are identical for all visitors. Keep sessions and CSRF tokens private.
