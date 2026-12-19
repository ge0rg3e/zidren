# Vercel

GitHub Actions builds your app and sends the prebuilt output to Vercel. You can leave Vercel’s Git integration disconnected.

## Deploy directly from GitHub Actions

Create a Vercel project. In the directory containing `zidren.toml`, run

```sh
zidren deploy --target vercel --init --prebuilt
```

Commit `vercel.json` and `.github/workflows/zidren-vercel.yml` to your default branch.

### Add GitHub secrets

Open **Settings → Secrets and variables → Actions** in your repository.

| Secret | Value |
| --- | --- |
| `VERCEL_TOKEN` | Vercel access token |
| `VERCEL_ORG_ID` | Team or account ID |
| `VERCEL_PROJECT_ID` | Project ID |

To find both IDs, run `npx vercel link` and open `.vercel/project.json`.

### Run the workflow

1. Open **Actions → Deploy to Cloud → Run workflow**.
2. Select your branch and choose `preview`. Open the deployment link to test it.
3. Run the same commit with `production` to publish on your domain.

**No deployment after a push?** This workflow starts manually.

### Apply new environment variables

Set runtime variables in Vercel for the intended environment. After saving, run **Deploy to Cloud** again with the same branch and target. This creates a fresh deployment even if the Rust executable comes from the build cache. The dashboard can refuse **Redeploy** for prebuilt output.

Keep database URLs and OAuth credentials in the server environment. The three GitHub secrets above authorize the deployment. They do not initialize your database.

## What gets built

The runner downloads the pinned Zidren CLI, generates the UI and compiles Rust when needed. Vercel receives only `.vercel/output`. See [serverless limits](/docs/serverless.md#what-changes-on-serverless).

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
