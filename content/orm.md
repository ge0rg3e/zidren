# Zidren ORM

Use `ctx.orm` in Rust loaders, actions and JSON handlers. Zidren selects the driver at startup.

**Version note.** The 0.4.8 release uses SQLx directly for model queries. The framework's main branch now runs model queries and transactions through SeaORM on the same SQLx pool. Keep your `Model` implementation, `#[derive(sqlx::FromRow)]` and existing SQL migrations. You can continue to call `ctx.orm.model::<Book>()` without defining SeaORM entities.

## Try it locally

Run the books API from the framework checkout.

```sh
cd examples/orm
zidren dev
```

Try [all books](http://127.0.0.1:3006/api/books) or [available books](http://127.0.0.1:3006/api/books?available=true). By default, `ctx.orm` shares the SQLite file with `ctx.db` through a separate pool.

## Remote PostgreSQL, MySQL and MariaDB

Set one `ZIDREN_DATABASE_URL` in server secrets. Percent-encode special characters in credentials.

| Driver | Example URL |
| --- | --- |
| PostgreSQL | `postgresql://app:PASSWORD@db.example.com:5432/books` |
| MySQL | `mysql://app:PASSWORD@db.example.com:3306/books` |
| MariaDB | `mariadb://app:PASSWORD@db.example.com:3306/books` |

Use the same database and branch for migrations and serving. If your secret manager supplies a direct connection URL in `BOOKS_DATABASE_URL`, run the following in a shell with access to that secret.

```sh
export ZIDREN_DATABASE_URL="$BOOKS_DATABASE_URL"
zidren db check
zidren db migrate
zidren dev
```

`zidren db check` tests connectivity. Run `zidren db migrate` to apply the schema. Changing the URL leaves existing records in the original database.

Each Zidren ORM pool allows up to eight connections with a ten-second acquisition timeout. Each warm serverless instance can have its own pool. Include any extra pools your application creates when calculating your connection budget.

Remote connections verify the TLS certificate and hostname. For a private certificate authority, URL-encode the path to its certificate on the server in `sslrootcert` for PostgreSQL or `ssl-ca` for MySQL. Plaintext requires an explicit `sslmode=disable` on loopback.

## PostgreSQL on Neon

1. Choose a [Neon region](https://neon.com/docs/introduction/regions) near the server running your Rust code. For a [Vercel function in Frankfurt](https://vercel.com/docs/regions) (`fra1`), choose AWS Europe (Frankfurt). Moving existing data to another region requires a new Neon project and a data migration.
2. Select the database and branch in Neon. Use the **direct** URL for schema migrations. Set `ZIDREN_AUTH_STORAGE=orm` before migrating if the same database will store accounts and sessions.
3. For application traffic, use the direct endpoint or the [pooled endpoint](https://neon.com/docs/connect/connection-pooling) for that same branch. The pooled hostname includes `-pooler`. Both work with Zidren's own connection pool. Use a direct endpoint for operations that require session affinity.

```text
postgresql://ROLE:PASSWORD@DIRECT_HOST/DATABASE?sslmode=verify-full
postgresql://ROLE:PASSWORD@POOLED_HOST/DATABASE?sslmode=verify-full
```

**Check the connection options.** SQLx 0.9.1 cannot negotiate SCRAM-SHA-256-PLUS. Zidren rejects `channel_binding=require`. The URLs above verify the certificate and hostname but do not enforce channel binding. Use them only when your policy permits this. Zidren 0.4.8 rejects the `channel_binding` parameter in any form.

## Local SQLite storage

SQLite is the default when `ZIDREN_DATABASE_URL` is absent. [Choose a local file](/docs/database.md#choose-a-sqlite-file) with `ZIDREN_DB`. Run `zidren db migrate` to initialize a new file.

## Unified storage

| Environment | Application models | Accounts, sessions and organizations |
| --- | --- | --- |
| Both variables unset | SQLite | SQLite |
| Only `ZIDREN_DATABASE_URL` set | Remote | SQLite |
| Remote URL and `ZIDREN_AUTH_STORAGE=orm` | Remote | Same remote database |

To try the third option, open `examples/auth` with a fresh PostgreSQL, MySQL or MariaDB database. Keep the same storage mode, database and branch for migrations and serving.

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

**Existing accounts** need a separate data migration. Running migrations in a new database creates tables without copying data. Back up the old store, preserve user IDs and verify account ownership before connecting an existing application database. Reusing an ID for a different account could expose private records.

## Session reads and transactions

Resuming a valid session uses one SQL lookup. Loading the signed-in user's account details can add another query. Explicit transactions keep their own connection. PostgreSQL read-only identity transactions use a repeatable-read snapshot.

On the framework's main branch, PostgreSQL creates an anonymous session and removes expired sessions in one statement. Remote pools skip the extra connection check on acquisition when the connection has been idle for less than five seconds. Native JSON writes with a missing CSRF header fail before session loading. A matching header still requires a valid session.

## Create the books table

In your own app, run `zidren make migration create_books --orm` and paste this SQL into the new file in `database/orm/`. The example app already includes it.

```sql
CREATE TABLE books (
    id BIGINT PRIMARY KEY,
    title VARCHAR(120) NOT NULL,
    available BOOLEAN NOT NULL
);

INSERT INTO books (id, title, available) VALUES
    (1, 'The Moonstone', TRUE),
    (2, 'The Time Machine', FALSE);
```

## Seed test data

Create `database/seed.sql` in a database-backed project. For the SQLite books table above, use a repeatable insert so a second run leaves existing rows alone.

```sql
INSERT INTO books (id, title, available)
VALUES (3, 'The Secret Garden', TRUE)
ON CONFLICT(id) DO NOTHING;
```

```sh
zidren db seed
```

Zidren applies pending migrations first, then runs the trusted SQL in its own transaction against the ORM database. A failed insert rolls back transactional seed writes. Applied migrations stay in place. The script runs on every invocation, so keep schema changes and transaction control in migrations or outside the script. Production executables omit the seed data.

Local SQLite follows `ZIDREN_DB`. If `ZIDREN_DATABASE_URL` is set, confirm it points to a disposable database, adapt the SQL to its dialect and use `zidren db seed --remote`. Without that flag the command refuses to seed the configured URL.

## Define a model

Define `Book` in `app/lib.rs` and import it with `use crate::app::Book;`.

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

Start a [handler](/docs/api.md) query with `ctx.orm.model::<Book>()`.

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

`all()` returns a vector, `first()` an optional model and writes the affected row count. Equality filters combine with `AND` and bind strings, signed 64-bit integers or booleans.

Use constant identifiers with ASCII letters, digits or underscores. Scope private records to the current account. Updates and deletes require filters.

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

Development applies SQLite migrations automatically. Run `zidren db migrate` for remote databases. With unified storage, Zidren creates identity tables first and rejects migrations under `database/migrations/`. Put shared SQL in `database/orm/`.

Standalone builds embed SQL. Run the executable with `db-check`, then `migrate`, then without arguments.
