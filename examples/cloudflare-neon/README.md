# Pinboard with Zidren and Neon

Each account has a private board. Zidren provides the email forms, password hashing, sessions and auth routes through [built-in HTTP auth](../../docs/auth.md#email-auth-on-http-routes). The app only defines its health and notes APIs.

1. Build the CLI from this checkout. Version 0.5.1 predates built-in HTTP auth.
2. Run `zidren db auth-schema` and execute its output in the Neon SQL Editor. Then run [database/items.sql](database/items.sql) in the same database. Existing public notes remain unassigned and hidden. Retire any old public API connected to this database before storing private notes.
3. Set `ZIDREN_DATABASE_URL` to the Neon connection string at runtime. Keep it out of Git and public assets. For native or Docker hosting behind HTTPS, also set `ZIDREN_HTTPS=1`.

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

Register at `/register/`, add a note, then sign out. A second account should see an empty board. Sign back in with the first account to see the note again.

`GET /api/items` lists the latest 50 notes for the current user. `POST /api/items` adds a note. `GET /api/items/1` returns 404 if note 1 belongs to another user. All three require a session.
