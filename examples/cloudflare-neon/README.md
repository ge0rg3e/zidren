# Cloudflare Neon Demo

This example uses Zidren pages and `app/serverless.mjs` for a Cloudflare Worker API backed by Neon HTTP SQL.

```sh
zidren deploy --target cloudflare
cd dist/cloudflare
npx wrangler secret put NEON_SQL_URL
npx wrangler secret put NEON_API_KEY
npx wrangler deploy --name zidren-neon-demo
```

The sample is intentionally small. Passwords are plain text for demonstration only. Replace this with a password hash and a signed session token before production.
