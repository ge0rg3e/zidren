# Cache and server state

Write HTTP handlers, background jobs and schedules in Rust. A project that uses only `HttpContext` can start with `zidren dev` without creating a database, installing a service or running migrations.

Use `ctx.cache()` to store application values. A cache hit here still runs the handler. For a public response that can be served without invoking Rust, see [HTTP caching on Vercel](/docs/serverless/vercel.md#api-latency-and-caching). The [GitHub Actions build cache](/docs/serverless/vercel.md#when-rust-recompiles) stores build inputs and executables separately.

## Try the demo

Run the [cache playground](https://github.com/zidren-lab/zidren/tree/main/examples/state) from the framework checkout.

```sh
cd examples/state
zidren dev
```

Open [localhost:3021](http://127.0.0.1:3021/). Click **Queue sample** and watch the worker cache a result for 20 seconds. **Clear cache** removes it immediately. A recurring job writes a new sample every 30 seconds. All visitors see the same public sample.

## Choose a driver

Set one project-wide option in `zidren.toml` for the cache, [background jobs](/docs/jobs.md) and [schedule timing](/docs/scheduler.md). Keep handler code and schedule definitions in the application.

```toml
state = "memory"
```

| Value | Where state lives | Production worker |
| --- | --- | --- |
| `"memory"` | RAM inside one server process. Restarting clears values, jobs and schedule progress | Embedded in each server |
| `"database"` | SQLite by default, or PostgreSQL, MySQL or MariaDB with [unified storage](/docs/orm.md#unified-storage) | Separate process |
| `"redis"` | Shared Redis instance. Retention depends on its persistence and eviction settings | Separate process |

Restart development or rebuild after editing the option. Changing drivers does not transfer queued jobs or cache entries. Drain pending work before switching.

### Automatic selection

- The CLI generates `HttpContext` for `zidren make api`, `zidren make server` and `zidren make jobs`. Use it on each public handler, including middleware. These apps default to memory. Memory and Redis builds without database features omit SQLite and SQLx.
- Existing handlers using `Context` default to database storage. To make a simple project database-free, use `HttpContext` throughout or explicitly select memory or Redis. A database-free build has no ORM, SQL, account or payment methods.
- Templates with authentication or private uploads, Stripe webhooks and SQL migrations enable database support. In these apps, `state = "redis"` or `state = "memory"` still moves the cache, queue and schedule timing to the chosen driver. Accounts, payment records, upload metadata and application tables remain in SQL. For Rust-only account or ORM handlers without those signals, use `Context` with the default settings or select `"database"`.
- Development applies local SQLite migrations automatically. Apply remote migrations explicitly. For deployed database builds, run `./dist/zidren-app migrate` before serving. Skip database commands entirely in HTTP-only memory and Redis builds.

## Cache API

Save this public endpoint in `app/routes/api/banner/api.rs`. The first request stores the banner for a minute. Subsequent requests reuse it until expiry or invalidation.

```rust
use zidren_actions::{Data, HttpContext, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    let cache = ctx.cache();
    if let Some(banner) = cache.get("public:banner")? {
        return Ok(banner);
    }
    let banner = json!({"title": "Welcome to Zidren"});
    cache.put("public:banner", banner.clone(), 60)?;
    Ok(banner)
}
```

| Call | Result |
| --- | --- |
| `ctx.cache().get(key)?` | `Option<Data>`. Missing or expired keys return `None` |
| `ctx.cache().put(key, value, seconds)?` | Replace a JSON value and set a new expiry, from 1 second to 30 days |
| `ctx.cache().forget(key)?` | Remove the key. Succeeds if it is already absent |
| `ctx.cache().driver()` | `"memory"`, `"database"` or `"redis"` |

Use keys of 1 to 256 bytes and values of at most 16 KiB of serialized JSON. Keys are application-wide. Check authorization and include a trusted account or tenant ID in private keys. Concurrent misses can compute the same value twice. Treat a storage error separately from a cache miss.

## Redis setup

Set `state = "redis"` and supply these environment variables to both the server and worker. This example uses a local Redis instance. Use a disposable instance for development.

```sh
ZIDREN_REDIS_URL=redis://127.0.0.1:6379/ \
ZIDREN_REDIS_PREFIX=playground_dev \
zidren dev
```

Use a Redis server supporting `GETDEL`, `TIME` and transactions with `WATCH`. Remote connections require `rediss://` with certificate verification. Keep credentials in the process environment. The prefix accepts 1 to 64 ASCII letters, digits, underscores or hyphens. Use a different prefix for every application, environment and identity database. Change it when replacing a database. A connection failure surfaces an error instead of silently switching to memory.

## Worker behavior and limits

- With memory, start just the web server. Each replica runs its own schedules and has its own queue. Separate worker and `schedule run` commands cannot share that process. Use a single replica or switch to shared storage.
- With Redis or SQL, development starts a worker unless `ZIDREN_WORKER=0`. In production, run `./dist/zidren-app worker` alongside the server when the project defines jobs. Use the same settings for both processes.
- Memory stores at most 4096 cache entries and one-time notices combined. Memory and Redis keep at most 256 job records, discarding finished records first. Dispatch returns `Error::RateLimited` when all slots are active. Redis stores queue and schedule progress together in a single transactionally updated JSON value. Use it for modest queues. Choose SQL for a larger job history.
- HTTP-only apps use a separate browser cookie with a one-hour lifetime for form protection and job ownership. Clearing it loses access to that browser's job statuses. Use account authentication for private operations. Middleware request limits remain local to each process.
