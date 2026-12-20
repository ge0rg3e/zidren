# Cloudflare Workers

Deploy public pages and Rust APIs from the same Zidren project. Zidren generates the Worker and compiles Rust handlers to WebAssembly. Write pages in `.zidren` and handlers in `api.rs`. Leave `app/serverless.mjs` out of the project.

[Try Pinboard](https://zidren-app.ge0rg3e.workers.dev/) or [open its source](https://github.com/zidren-lab/zidren/tree/v0.5.2/examples/cloudflare-neon) for a Tailwind app with email sign-in, private notes and Neon PostgreSQL.

## Deploy from GitHub Actions

Create `.github/workflows/deploy.yml` in the repository containing `zidren.toml`. Replace `my-zidren-app` with your Worker name. The workflow deploys on pushes to `main` and supports manual runs.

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
      - uses: zidren-lab/deploy-action@c98ae45bef8248e205a2ea9cc5bf71574788cd0b
        with:
          platform: cloudflare
          zidren-version: '0.5.2'
          cloudflare-worker-name: my-zidren-app
          cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

Add the two deployment secrets under **GitHub → Settings → Secrets and variables → Actions**. The database URL belongs on the Worker.

| Name | Purpose | Where to get it |
| --- | --- | --- |
| `CLOUDFLARE_API_TOKEN` | Lets GitHub publish the Worker | [Cloudflare API Tokens](https://dash.cloudflare.com/profile/api-tokens) |
| `CLOUDFLARE_ACCOUNT_ID` | Selects the account that owns the Worker | [Find your account ID](https://developers.cloudflare.com/fundamentals/account/find-account-and-zone-ids/) in Cloudflare |
| `ZIDREN_DATABASE_URL` | Connects the running Worker to Neon for SQL and email auth | **Neon → Connect** for the selected branch, database and app role |

### Restrict the API token

1. Open [API Tokens](https://dash.cloudflare.com/profile/api-tokens), create a token and choose **Start from scratch**.
2. Add an **Account policy** with **Workers Scripts → Write** (also called **Edit**).
3. Under account resources, choose **Include → Specific account** and select the account matching `CLOUDFLARE_ACCOUNT_ID`.
4. Create the token and copy it into GitHub. The default `workers.dev` deployment needs no Zone or User policies.

Choose **Actions → Deploy to Cloudflare → Run workflow**. Open the `workers.dev` URL printed in the deployment log. The action version and the Zidren CLI version are pinned separately. Update `zidren-version` when you upgrade the CLI used by CI.

### Tailwind on Ubuntu

The Zidren 0.5.2 Linux release selects a musl build of Tailwind that can fail on Ubuntu. If `app/global.css` imports Tailwind, insert this step between checkout and deployment. It compiles the stylesheet in the runner workspace using the verified Ubuntu-compatible binary.

```yaml
      - name: Compile Tailwind CSS for Ubuntu
        run: |
          cd "$RUNNER_TEMP"
          curl -fsSL --retry 3 https://github.com/tailwindlabs/tailwindcss/releases/download/v4.3.5/tailwindcss-linux-x64 -o tailwindcss
          echo "e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc  tailwindcss" | sha256sum -c -
          chmod +x tailwindcss
          cd "$GITHUB_WORKSPACE/app"
          "$RUNNER_TEMP/tailwindcss" -i global.css --silent > "$RUNNER_TEMP/compiled.css"
          mv "$RUNNER_TEMP/compiled.css" global.css
```

## Connect Neon

After the first deploy, open **Workers & Pages → your Worker → Settings → Variables and Secrets**. Add [a secret](https://developers.cloudflare.com/workers/configuration/secrets/) named `ZIDREN_DATABASE_URL`, paste the Neon PostgreSQL URL and deploy the change. Use a direct or pooled `ep-*.neon.tech` endpoint. A GitHub Actions secret alone leaves the Worker without a database connection.

For email accounts, follow [the auth setup](/docs/authentication.md#email-auth-on-serverless) before registering. For Pinboard, apply [database/items.sql](https://github.com/zidren-lab/zidren/blob/v0.5.2/examples/cloudflare-neon/database/items.sql) in the same Neon branch after the identity schema. Existing notes without an owner stay hidden.

## Dynamic API routes

Cloudflare serves prerendered HTML. List concrete page URLs in [static.paths](/docs/deployment/static.md#dynamic-paths). API parameters resolve on every request, so new note IDs work immediately.

Save this handler as `app/routes/api/items/[id]/api.rs` to fetch a private note. The owner ID comes from the session. A missing note and a note owned by someone else both return 404.

```rust
use zidren_actions::{Data, Error, HttpContext, Result};

pub async fn get(ctx: &HttpContext) -> Result<Data> {
    let user = ctx.require_user().await?;
    let id = ctx.params.get("id").ok_or(Error::NotFound)?;
    id.parse::<i32>().map_err(|_| Error::NotFound)?;
    ctx.sql(
        "SELECT id, title FROM zidren_items WHERE id = $1 AND user_id = $2",
        &[id, &user.id.to_string()],
    )
    .await?
    .pop()
    .ok_or(Error::NotFound)
}
```

## Deploy from your terminal

Run these commands from the project root with Rust, Node.js and Zidren installed.

```sh
npx wrangler login
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler deploy --name my-zidren-app
```

Zidren regenerates `dist/cloudflare` on each build. For a Rust API, the package includes `worker.mjs`, `api.wasm`, `wrangler.toml` and `public/`. Use the same Worker name for deployments and secrets.

## Troubleshooting

| Symptom | Check |
| --- | --- |
| Missing Vercel credentials | Set `platform: cloudflare` under `with`. |
| Wrangler asks for a name | Set `cloudflare-worker-name` or pass `--name` in the terminal. |
| Registration returns 500 | Verify the Worker secret, Neon branch, identity tables and permissions of the app role. An anonymous session check can succeed without querying Neon. |
| The site still shows the old pages | Check the deployed commit in Actions. Changing the CLI version leaves the app source unchanged. |
