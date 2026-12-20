# Zidren + Neon

This public board uses Zidren pages and Rust API routes. Anyone can read and add items. Use a disposable Neon database and keep private data out of this demo. The login and registration routes are placeholders.

1. Build the CLI from the Zidren checkout containing `HttpContext::sql`. Version 0.5.1 predates this API.
2. Run [database/items.sql](database/items.sql) in the Neon SQL Editor. Give the app role SELECT and INSERT on zidren_items.
3. Copy the PostgreSQL connection string from Neon’s Connect dialog. Set it as `ZIDREN_DATABASE_URL` at runtime. Keep it out of Git and public assets.

The same pages and Rust routes run on all four targets. Choose one command from this directory with the new CLI on PATH.

| Target | Command | Where to set the database URL |
| --- | --- | --- |
| Local | `zidren dev` | Server environment |
| Docker | `zidren deploy --docker` | Container runtime environment |
| Vercel | `zidren deploy --target vercel` | Project environment variables |
| Cloudflare | `zidren deploy --target cloudflare` | Worker secrets |

After packaging for Cloudflare, publish with

```sh
cd dist/cloudflare
npx wrangler secret put ZIDREN_DATABASE_URL --name zidren-neon-demo
npx wrangler deploy --name zidren-neon-demo
```

Use the same Worker name for both commands. For local testing, put the secret in an untracked .dev.vars file in dist/cloudflare after packaging and run `npx wrangler dev` there.

Open /dashboard/, add an item and reload. GET /api/items lists the latest 50 items. GET /api/items/1 looks up a single item. The dashboard uses Zidren’s HTTP client for CSRF-protected POST requests.
