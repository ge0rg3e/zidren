# Configuration

Create one `zidren.toml` in the project root. Run project commands from this directory. The CLI reads this file before starting the server.

## Project settings

```toml
name = "Field notes"
port = 3000
render = "hybrid"
```

| Key | Default | Effect |
| --- | --- | --- |
| `name` | Required | Page title when no explicit title is supplied |
| `port` | `3000` | Default port in development and the compiled server |
| `render` | `"hybrid"` | Choose `"server"`, `"client"` or `"hybrid"` |
| `state` | Automatic | Choose `"memory"`, `"redis"` or `"database"` for [cache, jobs and schedule timing](/docs/cache.md#choose-a-driver) |
| `strict_links` | `false` | Check [literal links and generate typed URLs](/docs/routing.md#typed-routes-and-link-checks) |
| `openapi` | `false` | Serve [OpenAPI and Swagger UI](/docs/api.md#openapi-and-swagger-ui) |
| `[navigation_options]` | Optional | Set [prefetch and transition duration](/docs/navigation.md#link-prefetching) |
| `[hybrid]` | Optional | [Prerender public paths and regenerate HTML](/docs/deployment.md#prerendering-and-regeneration) |
| `[islands]` | Optional | [Defer interactive components](/docs/components.md#islands-and-deferred-javascript) on server pages |
| `[plugins]` | Optional | Register [commands and build hooks](/docs/cli.md#command-plugins) |
| `[seo]` | Optional | Set `site_url` and configure [social previews, the sitemap and robots.txt](/docs/seo.md) |
| `static.paths` | `[]` | Concrete URLs to [prerender](/docs/deployment/static.md#dynamic-paths). The [Vercel Rust adapter](/docs/serverless/vercel.md#dynamic-pages) can render other values on demand |
| `navigation` | `true` | Set to `false` to use native links and GET forms throughout the project |

See [navigation](/docs/navigation.md) for per-link and per-form overrides. A page may override [rendering](/docs/pages.md#rendering-modes) with `<zidren:options render="server" />`. That page uses native links and forms. Change the development address with `zidren dev --host 127.0.0.1 --port 3100`.

Put top-level keys such as `openapi` and `strict_links` before the first TOML table header. The new options require the [development build](/docs/installation.md#development-build).

## Environment variables

With the [development build](/docs/installation.md#development-build), put `NAME=value` pairs in `.env` in the project root and restart Zidren after editing them.

```sh
ZIDREN_AUTH_URL="http://localhost:3000"
ZIDREN_DB="./database/app.sqlite3"
```

Zidren loads `.env`, then `.env.development` for local commands or `.env.production` for builds, deployments and standalone executables. Finally, `.env.local` overrides both files. Variables already set by the shell or hosting platform always take priority.

Standalone executables read settings from the working directory at startup. Supply the files or environment variables on the host. Keep credentials outside templates, public assets and version control.

| Variable | Use |
| --- | --- |
| `HOST`, `PORT` | Override the standalone address. The default host is `127.0.0.1` |
| `ZIDREN_REDIS_URL` | [Redis connection URL](/docs/cache.md#redis-setup) for `state = "redis"`. Use `rediss://` for remote servers |
| `ZIDREN_REDIS_PREFIX` | Required with Redis. Set a unique prefix per app, environment and identity database |
| `ZIDREN_WORKER` | Set to `0` to run a separate development worker with Redis or SQL |
| `ZIDREN_DB` | Local SQLite file, defaulting to `.zidren/app.sqlite3` |
| `ZIDREN_DATABASE_URL` | Optional [remote ORM connection](/docs/orm.md). Leave unset for SQLite |
| `ZIDREN_AUTH_STORAGE` | `sqlite` by default. Choose `orm` with a remote URL for [unified storage](/docs/orm.md#unified-storage) |
| `ZIDREN_HTTPS` | Set to `1` for secure cookies behind a trusted HTTPS proxy |
| `ZIDREN_AUTH_API` | Enable the [optional JSON auth endpoints](/docs/authentication.md#optional-json-endpoints) with `session`, `email` or `email,register` |
| `ZIDREN_AUTH_URL` | Public origin used to construct callback URLs for social sign-in |
| `ZIDREN_PASSKEY_ORIGIN` | Exact public HTTPS origin for [passkey sign-in](/docs/authentication/passkeys.md#configure-the-server) |
| `ZIDREN_2FA_KEY` | Stable 32-byte encryption key in lowercase hex for [two-factor authentication](/docs/authentication/two-factor.md#configure-the-server) |
| `ZIDREN_AUTH_PROVIDERS` | Comma-separated [provider IDs](/docs/authentication.md#social-sign-in) in display order |
| `ZIDREN_SMTP_HOST`, `ZIDREN_SMTP_USER` | SMTP host and username for [production mail](/docs/sessions.md#production-mail) |
| `ZIDREN_SMTP_PASSWORD`, `ZIDREN_MAIL_FROM` | SMTP password and sender address |
| `ZIDREN_SMTP_TLS`, `ZIDREN_SMTP_PORT` | [SMTP encryption and port](/docs/mail.md#smtp-delivery). Defaults to implicit TLS on 465 |
| `ZIDREN_SMTP_CA` | Optional additional trusted PEM certificate for a private SMTP server |

## Local and remote storage

For a custom SQLite path, run these commands from an app with [database support](/docs/cache.md#automatic-selection). The database path applies to this server process.

```sh
unset ZIDREN_DATABASE_URL ZIDREN_AUTH_STORAGE
ZIDREN_DB="./database/app.sqlite3" \
zidren dev
```

For deployment, use an absolute path on persistent storage. The ORM uses a separate pool even when it points to the same file. See [SQLite and migrations](/docs/database.md) for direct SQL and [Zidren ORM](/docs/orm.md) for typed models.
