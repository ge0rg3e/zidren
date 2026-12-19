# Zidren ORM

Use `ctx.orm` in Rust loaders, actions and JSON handlers. Zidren selects the driver at startup. SeaORM builds and executes model queries and transactions on the existing SQLx pool. Models keep their `sqlx::FromRow` derive and `Model` implementation. Existing SQL migrations and their checksums stay unchanged.

## Try it locally

Run the books API from the framework checkout.

```sh
cd examples/orm
zidren dev
```

Try [all books](http://127.0.0.1:3006/api/books) or [available books](http://127.0.0.1:3006/api/books?available=true). By default, `ctx.orm` shares the SQLite file with `ctx.db` through a separate pool.

## Connect to a remote database

Create a database at your provider. Set **one** of these example URLs in the server process environment as `ZIDREN_DATABASE_URL`. Replace the placeholders and percent-encode special characters in credentials. Keep the actual value in your deployment's secret store, outside project files and browser code.

| Driver | Example URL |
| --- | --- |
| PostgreSQL | `postgresql://app:PASSWORD@db.example.com:5432/books` |
| MySQL | `mysql://app:PASSWORD@db.example.com:3306/books` |
| MariaDB | `mariadb://app:PASSWORD@db.example.com:3306/books` |

If your secret manager supplies `BOOKS_DATABASE_URL`, use the same connection for the check, migrations and development server.

```sh
set -a
ZIDREN_DATABASE_URL="$BOOKS_DATABASE_URL"
set +a

zidren db check
zidren db migrate
zidren dev
```

`zidren db check` runs a connection probe without applying migrations. Set the same variable for migration and serving. A bad URL or failed connection stops startup. Unset both `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE` to return to the SQLite defaults. Changing the URL does not copy existing records.

The pool uses up to eight connections per server process and a ten-second acquisition timeout. Remote connections verify the certificate and hostname using [PostgreSQL VerifyFull](https://docs.rs/sqlx/0.9.1/sqlx/postgres/enum.PgSslMode.html#variant.VerifyFull) or [MySQL and MariaDB VerifyIdentity](https://docs.rs/sqlx/0.9.1/sqlx/mysql/enum.MySqlSslMode.html#variant.VerifyIdentity). For a private certificate authority, use the driver's CA parameter, such as `sslrootcert` for PostgreSQL or `ssl-ca` for MySQL, with a URL-encoded path on the server. Plaintext requires explicit `sslmode=disable` on loopback.

## PostgreSQL on Neon

Use the direct host from the Neon connection dialog for schema setup. Choose the database and branch that the application will use. See [Neon connection pooling](https://neon.com/docs/connect/connection-pooling) for the differences between direct and pooled endpoints.

```text
postgresql://ROLE:PASSWORD@DIRECT_HOST/DATABASE?sslmode=verify-full
```

The PostgreSQL driver (SQLx 0.9.1) cannot negotiate SCRAM-SHA-256-PLUS. Zidren rejects `channel_binding=require` before connecting. Both `channel_binding=prefer` and `channel_binding=disable` allow a connection without channel binding. Remote connections still verify the TLS certificate and hostname. If channel binding is mandatory, use a driver that supports it. Changing the server region does not change this requirement.

For a native application with remote accounts, set `ZIDREN_AUTH_STORAGE=orm` alongside the database URL. Run `zidren db check` to test connectivity and `zidren db migrate` to apply the schema. A successful connection alone does not create identity tables. In a serverless environment each warm instance can open its own pool. Check the database connection budget before increasing concurrency.

## Unified storage

| Environment | Application models | Accounts, sessions and organizations |
| --- | --- | --- |
| Both variables unset | SQLite | SQLite |
| Only `ZIDREN_DATABASE_URL` set | Remote | SQLite |
| Remote URL and `ZIDREN_AUTH_STORAGE=orm` | Remote | Same remote database |

To try the third option, open `examples/auth` with a fresh PostgreSQL, MySQL or MariaDB database. Use the same environment for migrations and serving.

```sh
set -a
ZIDREN_DATABASE_URL="$ACCOUNTS_DATABASE_URL"
ZIDREN_AUTH_STORAGE="orm"
set +a

zidren db check
zidren db migrate
zidren dev
```

In this mode, the server stores passwords as hashes, sessions, one-time challenges, passkeys, encrypted second factors, teams, invitations and audit events in the selected database. Supply the same `ZIDREN_2FA_KEY` to every instance, including development if you enable authenticators. Identity writes serialize on a shared guard row. Keep transactions short. Account IDs and tenant IDs must refer to the same identity store on every instance.

Use `ctx.orm` for application data and `database/orm` for SQL. The server rejects local application migrations in unified mode. The `ctx.db` handle is a read-only in-memory connection for parameter conversion in this mode. Applications using SQLite directly, including Studio, should keep the default storage until their queries and migrations are ported. Set `ZIDREN_AUTH_STORAGE=sqlite` or unset it to keep local identities at `ZIDREN_DB` or `.zidren/app.sqlite3`. Remove both variables for SQLite everywhere.

**Existing accounts** need a separate data migration. Changing modes creates tables without copying data. Back up the old store, preserve user IDs and verify account ownership before connecting an existing application database. Reusing an ID for a different account could expose private records.

## Session reads and transactions

With remote identity storage, Zidren runs a standalone identity lookup directly through the pool. Resuming a valid session uses one SQL statement. PostgreSQL creates a new anonymous session and cleans up expired sessions in one statement. Sign-in, sign-out and token rotation retain their transactional checks. Remote pools check connections again on acquisition after five seconds of inactivity. Explicit transactions keep their own connection. PostgreSQL read transactions use a read-only, repeatable-read snapshot.

## Define a model

This model works with the [example migration](../examples/orm/database/orm/001_books.sql). Put shared models in `app/lib.rs` and import them in handlers with `use crate::app::Book;`.

```rust
use serde::Serialize;
use zidren_actions::Model;

#[derive(sqlx::FromRow, Serialize)]
pub struct Book {
    pub id: i64,
    pub title: String,
    pub available: bool,
}

impl Model for Book {
    const TABLE: &'static str = "books";
}
```

In a handler, create a query with `ctx.orm.model::<Book>()`. Each operation below runs immediately.

```rust
let books = ctx.orm.model::<Book>().filter("available", true).all()?;
let book = ctx.orm.model::<Book>().filter("id", 1).first()?;

ctx.orm.model::<Book>()
    .set("id", 3)
    .set("title", "A Room with a View")
    .set("available", true)
    .insert()?;
ctx.orm.model::<Book>().filter("id", 3).set("available", false).update()?;
ctx.orm.model::<Book>().filter("id", 3).delete()?;
```

`all()` returns a vector. `first()` returns an optional model. Writes return the affected row count. Filters use equality and combine with AND. Values are bound parameters supporting text, signed 64-bit integers and booleans. Use constant table and column names containing ASCII letters, numbers or underscores. Both `update()` and `delete()` require a filter. Scope private records to the current account in every query.

## Sort and paginate

Chain `order_by` or `order_by_desc` on reads, ending with a unique tie-breaker. Map incoming sort keys to known columns.

```rust
let total = ctx.orm.model::<Book>().filter("available", true).count()?;
let page = ctx.orm.model::<Book>()
    .filter("available", true)
    .order_by("title")
    .order_by_desc("id")
    .paginate(1, 20)?;
```

`paginate(page, per_page)` requires ordering and positive values starting at one. Results include `items`, `page`, `per_page`, `total` and `last_page`. Empty results have zero pages. Out-of-range pages return no items.

Count and page queries run separately, so concurrent writes can affect totals. Try [page two](http://127.0.0.1:3006/api/books?page=2&per_page=1&sort=-title).

## Relations, aggregates and transactions

`with_many` loads children in one extra query and returns `(parent, children)` pairs. Use unique integer IDs and scope parents to the authorized user.

```rust
let projects = ctx.orm.model::<Project>()
    .filter("owner_id", ctx.require_user()?.id)
    .with_many::<Task>("project_id", |p| p.id, |t| t.project_id)?;
```

Read-only inner joins return one base row per match. Filters and sorting apply to the base model. An empty `filter_in` matches nothing.

`count()` returns zero for empty results. Integer aggregates `sum`, `min` and `max` return `Option<i64>`.

```rust
let user = ctx.require_user()?.id;
ctx.orm.transaction(|tx| {
    let updated = tx.model::<Project>().filter("owner_id", user)
        .filter("id", project_id).set("archived", true).update()?;
    if updated != 1 {
        return Err(zidren_actions::Error::Forbidden);
    }
    tx.model::<Task>().filter("project_id", project_id)
        .set("archived", true).update()?;
    Ok(())
})?;
```

Errors roll back the transaction. Use `tx.model` throughout. `ctx.orm` takes a separate connection.

## Migrations

`zidren make migration create_books --orm` creates SQL in `database/orm/`. Keep portable SQL there and driver-specific files in `postgres/`, `mysql/`, `mariadb/` or `sqlite/`. Shared and selected files run in numeric order. Use unique positive numbers and add new migrations for changes.

Development applies SQLite migrations automatically. Run `zidren db migrate` for remote databases. Identity tables come first. `database/migrations/` always targets local SQLite.

Standalone builds embed SQL. Run the executable with `db-check`, then `migrate`, then without arguments.

## Verify the drivers

For identity tests, set `ZIDREN_ORM_TEST_URL` to a disposable database, set `ZIDREN_AUTH_STORAGE=orm` and run `cargo test -p zidren-actions remote_identity -- --ignored`. Build `examples/auth` and run `python tests/remote_auth.py` from the repository root with Playwright and Chromium installed. This exercises a virtual passkey, second factors and persistence across restarts. These tests leave test accounts in the database.

After running `zidren db migrate` inside `examples/orm`, run `python tests/orm.py` from the repository root. This uses a temporary SQLite file. Set `ZIDREN_ORM_DEMO_TEST_URL` to run the example against a dedicated empty server database. For the Rust CRUD suite, use a separate empty database in `ZIDREN_ORM_TEST_URL` and run `cargo test --release -p zidren-actions remote_models_and_migrations -- --ignored`. Both remote tests create persistent test tables.

## Seed test data

Create `database/seed.sql` in a database-backed application. For example, with a SQLite table created by a migration, use

```sql
INSERT INTO books (id, title) VALUES (1, 'Demo') ON CONFLICT(id) DO NOTHING;
```

Run `zidren db seed`. Migrations run first. Each invocation runs the trusted SQL again in its own transaction against the ORM database, so use repeatable inserts. Keep transaction control and schema changes out of seed files. A failed insert rolls back transactional seed writes. Applied migrations remain in place.

Local SQLite follows `ZIDREN_DB`. If `ZIDREN_DATABASE_URL` is set, check that it points to a disposable database and explicitly use `zidren db seed --remote`. Production executables omit the seed data.
