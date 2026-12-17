# Middleware

Use `app/middleware.rs` to check requests before they reach a page loader, form action or JSON handler. Zidren discovers the file automatically. The application can have a single public `handle` function here. It can call other Rust helpers.

Use `&HttpContext` for [database-free handlers](/docs/cache.md#automatic-selection) that only need request data and rate limits. The following example also checks accounts and roles, which require SQL.

For [native realtime endpoints](/docs/realtime.md#middleware-and-access-checks), middleware runs when the client connects. Apply limits to new connections here and validate individual messages in the WebSocket handler.

## Intercept requests

Save this as `app/middleware.rs` and restart the development server.

```rust
use zidren_actions::{Context, Request, Result, organizations::Role};

pub fn handle(ctx: &Context, req: &Request<'_>) -> Result<()> {
    if req.route == "/private" {
        ctx.require_user()?;
    }
    if req.route == "/admin" {
        ctx.require_role(Role::Admin)?;
    }
    if req.route == "/api/estimate" && req.method == "POST" {
        req.limit("quotes", 10, 60)?;
    }
    Ok(())
}
```

Middleware runs before matched application pages and APIs. It receives the route pattern, decoded path, method, headers and socket peer. Static assets and reserved framework endpoints bypass it. The fixed window above allows ten requests per peer per minute in this server process. A reverse proxy can make multiple visitors share one peer. Use [organization transactions](/docs/authentication/organizations.md#protect-application-data) to recheck access when writing.

Use `req.route` to match a pattern such as `/projects/[id]` and `req.path` for the decoded URL path such as `/projects/42`. Read the parameter through `ctx.params`. Returning `Ok(())` continues to the handler. `require_role` checks the minimum role in the active organization, so an owner also passes an admin check. A missing session or insufficient role produces HTTP 403.

The limiter counts requests by bucket name and peer IP. Routes using the same bucket share the counter. Requests over the maximum return HTTP 429. Restarting a process clears its counters. Use a shared gateway for a limit across multiple processes.

## Test a protected route

Run `zidren dev` in `examples/launch` and open [the private page](http://127.0.0.1:3015/private) in a new browser session. Expect 403. Open [the planner](http://127.0.0.1:3015/) and submit eleven quotes in under one minute. Wait for each result before clicking again. The eleventh request returns 429. Refreshing the price uses GET, so it remains available.

The demo protects `/private` and limits quotes. The additional `/admin` rule above shows how to require an active [organization](/docs/authentication/organizations.md) with an admin or owner role.
