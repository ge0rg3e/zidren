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
      - uses: ge0rg3e/zidren/actions/deploy@809d4f61ddd952bae99d8a2df9488d2586f1b08d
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
      - uses: ge0rg3e/zidren/actions/deploy@809d4f61ddd952bae99d8a2df9488d2586f1b08d
        with:
          platform: cloudflare
          cloudflare-api-token: ${{ secrets.CLOUDFLARE_API_TOKEN }}
          cloudflare-account-id: ${{ secrets.CLOUDFLARE_ACCOUNT_ID }}
```

The action builds the Zidren app with `zidren deploy --target cloudflare`, generates the Worker package, and publishes it with Wrangler. Application source does not need Worker JavaScript.

| Variable | Where to get it |
| --- | --- |
| `CLOUDFLARE_API_TOKEN` | Create at [Cloudflare API Tokens](https://dash.cloudflare.com/profile/api-tokens). |
| `CLOUDFLARE_ACCOUNT_ID` | Cloudflare dashboard → Workers & Pages → account details |

Create the token from scratch with one permission: **Account → Workers Scripts → Edit**. Under **Account Resources**, choose **Include → Specific account** and select your account. Do not add Zone or User policies.

Add these as GitHub repository secrets under **Settings → Secrets and variables → Actions**.
