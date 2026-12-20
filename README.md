# Zidren Deploy Action

Build a Zidren application or standalone Rust Vercel export on a GitHub-hosted Linux x64 runner. The action uploads only the generated Build Output directory. No generated Git branches, external artifact hosting or Vercel Git connection are required.

## Quick examples

### Vercel

Create `.github/workflows/deploy.yml`:

```yaml
name: Deploy to Vercel
on: [push, workflow_dispatch]
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: zidren-lab/deploy-action@main
        with:
          platform: vercel
          vercel-token: ${{ secrets.VERCEL_TOKEN }}
          vercel-org-id: ${{ secrets.VERCEL_ORG_ID }}
          vercel-project-id: ${{ secrets.VERCEL_PROJECT_ID }}
```

The action builds the Zidren app, creates Vercel Build Output, and uploads it with the Vercel CLI.

| Variable | Where to get it |
| --- | --- |
| `VERCEL_TOKEN` | Vercel dashboard → Account Settings → Tokens |
| `VERCEL_ORG_ID` | `.vercel/project.json` after `vercel link`, or the Vercel project settings |
| `VERCEL_PROJECT_ID` | `.vercel/project.json` after `vercel link`, or the Vercel project settings |

Add these as GitHub repository secrets under **Settings → Secrets and variables → Actions**.

### Cloudflare Workers

Use the same workflow with this deployment step:

```yaml
name: Deploy to Cloudflare
on: [push, workflow_dispatch]
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: zidren-lab/deploy-action@main
        with:
          platform: cloudflare
          cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

The action builds the Zidren app with `zidren deploy --target cloudflare`, generates the Worker package, and publishes it with Wrangler. Application source does not need Worker JavaScript.

| Variable | Where to get it |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | Cloudflare dashboard → My Profile → API Tokens. Grant Workers Scripts edit access. |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare dashboard → Workers & Pages → account details |

Add these as GitHub repository secrets under **Settings → Secrets and variables → Actions**.

## Vercel

```yaml
name: Deploy
on: [push, workflow_dispatch]
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: zidren-lab/deploy-action@main
        with:
          platform: vercel
          vercel-token: ${{ secrets.VERCEL_TOKEN }}
          vercel-org-id: ${{ secrets.VERCEL_ORG_ID }}
          vercel-project-id: ${{ secrets.VERCEL_PROJECT_ID }}
```

### Cloudflare

```yaml
- uses: zidren-lab/deploy-action@main
  with:
    platform: cloudflare
    cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
    cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

## Vercel

Create `.github/workflows/deploy.yml` in a Zidren project:

```yaml
name: Deploy to Vercel
on:
  workflow_dispatch:
  push:
    branches: [main]
permissions:
  contents: read
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: zidren-lab/deploy-action@main
        with:
          platform: vercel
          vercel-token: ${{ secrets.VERCEL_TOKEN }}
          vercel-org-id: ${{ secrets.VERCEL_ORG_ID }}
          vercel-project-id: ${{ secrets.VERCEL_PROJECT_ID }}
          zidren-version: '0.5.0'
```

### Cloudflare Workers

Use the same action with Cloudflare credentials:

```yaml
name: Deploy to Cloudflare
on:
  workflow_dispatch:
  push:
    branches: [main]
permissions:
  contents: read
jobs:
  deploy:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: zidren-lab/deploy-action@main
        with:
          platform: cloudflare
          cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
          zidren-version: '0.5.0'
```

The Cloudflare mode runs `zidren deploy --target cloudflare` and publishes the generated `dist/cloudflare` package with Wrangler. Application source does not need Worker JavaScript.

## Deploy directly from GitHub Actions

The quick examples above are the complete workflows. The action builds the app on GitHub and publishes the generated deployment package.

## Inputs and output

The three required inputs map to the secrets in the example. `target` accepts `preview` (default) or `production`. Set `zidren-version` to an exact published CLI release to override the default `0.4.6`. The output `url` contains the deployment URL. The workflow's GitHub environment creates the deployment record automatically.

## Requirements

Zidren apps with a custom Rust function can set `custom-backend: 'true'`. Keep `zidren.toml`, page sources, `Cargo.toml`, `api/index.rs` and the export's `vercel.json` in Git. Reserve `public/` for generated output. The action renders pages on every run, copies optional hand-written assets from `static/`, and packages the custom entry point. Keep Rust build inputs outside `static/` and the frontend-only `.zidren`, CSS and Markdown files in `app/`. Changes to these files reuse the cached function.

For custom backends, include the generated renderer at `ZIDREN_VERCEL_PAGES` when set and call `zidren_page(method, path, query)` before forwarding API requests. Standard Zidren projects generate this integration automatically. The CLI packages a fresh private template bundle and routing rules alongside the cached executable. Template, component, CSS and UI route edits reuse the binary, while Rust handlers and Cargo dependencies invalidate it. Use a CLI release with external template support.

- Check out the app at the repository root. Use a static Zidren site, Rust API project or standalone Zidren Rust export with its original Vercel rewrites. JavaScript serverless adapters are unsupported.
- Use a clean Ubuntu x64 runner with rustup. On a cache miss the action downloads the Linux x64 CLI from the selected Zidren release and verifies its SHA-256 checksum. Choose a release with binary assets. A missing or corrupt download stops the job. The action installs the musl target and compiler, Node 24 and a pinned Vercel CLI. A cold Rust application build uses two Cargo jobs.
- Use trusted refs and protected environments for production. The upload step receives Vercel credentials. Do not expose production secrets to untrusted pull requests or scripts.
- The [Vercel CLI](https://vercel.com/docs/cli/global-options#token) authenticates from the environment. The action never pulls project secrets into a build. Provide any public build-time values separately.

## Test locally

Run `bash test.sh` with Bash, Node.js and Git. It checks cache invalidation, the contents of the upload directory, both target flags and the deployment URL using a local CLI stub.
