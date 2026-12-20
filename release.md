## Cloudflare dynamic pages and portable authentication

- Render dynamic Zidren pages on Cloudflare Workers at request time with route parameters and query values.
- Keep prerendered pages as the fast path while supporting new dynamic URLs without a rebuild.
- Share page rendering between native servers, Vercel functions and Cloudflare WebAssembly Workers.
- Add built-in email registration, sign-in, sign-out and Neon-backed sessions across deployment targets.
- Add private Neon-backed API examples and Cloudflare integration tests.

### Setup

Set ZIDREN_DATABASE_URL in the runtime environment for database-backed handlers and authentication. Run zidren db auth-schema and apply the generated SQL before using email authentication. Rendered HTML is public, so protect private data in API handlers with ctx.require_user().await?.

See the Cloudflare deployment guide and serverless overview in the Zidren documentation.
