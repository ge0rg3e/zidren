## Neon and built-in email auth

- Use `ctx.sql()` for parameterized Neon queries in async Rust HTTP handlers across local development, Docker, Vercel and Cloudflare Workers.
- Add email registration, sign-in and sign-out with Zidren forms. Zidren detects the actions and generates the matching HTTP endpoints automatically.
- Protect private API data with `ctx.require_user().await?`. Sessions expire after seven days. Password-only login is blocked for accounts with two-factor authentication enabled.
- Try [Pinboard](https://github.com/zidren-lab/zidren/tree/v0.5.2/examples/cloudflare-neon), a Tailwind example with private notes and dynamic API routes.

### Setup

Set `ZIDREN_DATABASE_URL` at runtime. For HTTP authentication, run `zidren db auth-schema` and apply the printed SQL to Neon. Keep private data behind authenticated APIs because prerendered HTML is public. See the [auth guide](https://github.com/zidren-lab/zidren/blob/v0.5.2/docs/auth.md#email-auth-on-http-routes).
