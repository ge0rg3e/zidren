# Zidren ORM

Use `ctx.orm` in a Rust loader, form action or JSON handler. One application build supports SQLite, PostgreSQL, MySQL and MariaDB. The server chooses the driver at startup.

## Try it locally

From a current checkout of the framework, run the books API. The example uses a read-only endpoint and two sample records.

```sh
cd examples/orm
zidren dev
```

Open [all books](http://127.0.0.1:3006/api/books) or [available books](http://127.0.0.1:3006/api/books?available=true). The endpoint reports the active driver and matching rows. With `ZIDREN_DATABASE_URL` unset, Zidren uses the same SQLite file as `ctx.db` through a separate connection pool.

## Remote PostgreSQL, MySQL and MariaDB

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

Zidren 0.4.8 validates URL parameters before connecting. A URL containing `channel_binding=require` fails with `Unsupported ZIDREN_DATABASE_URL option`. Changing the hostname alone leaves that option in place. The example uses TLS certificate and hostname verification. It does not enforce channel binding. If your database policy requires channel binding, this driver configuration is incompatible.

For a native application with remote accounts, set `ZIDREN_AUTH_STORAGE=orm` alongside the database URL. Run `zidren db check` to test connectivity and `zidren db migrate` to apply the schema. A successful connection alone does not create identity tables. In a serverless environment each warm instance can open its own pool. Check the database connection budget before increasing concurrency.

## Local SQLite storage

SQLite is the default when `ZIDREN_DATABASE_URL` is absent. [Choose a local file](/docs/database.md#choose-a-sqlite-file) with `ZIDREN_DB`. Run `zidren db migrate` to initialize a new file.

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

With remote identity storage, Zidren runs a standalone identity lookup directly through the pool. Resuming a valid session uses one SQL statement. Creating a session, fetching account details and running application queries can require additional statements. Explicit transactions keep their own connection. PostgreSQL read transactions use a read-only, repeatable-read snapshot.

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

This model maps rows from the books table. Put shared models in `app/lib.rs` and import them in handlers with `use crate::app::Book;`.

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

See [JSON API routes](/docs/api.md) for a complete handler using this model. In a handler, create a query with `ctx.orm.model::<Book>()`. Each operation below runs immediately.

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

Use `order_by` for ascending order and `order_by_desc` for descending order. Chain keys in priority order, ending with a unique column to break ties. These work with `first()`, `all()` and `paginate()`. Writes reject ordering. Use `count()` to count filtered rows without loading them.

```rust
let total = ctx.orm.model::<Book>().filter("available", true).count()?;
let page = ctx.orm.model::<Book>()
    .filter("available", true)
    .order_by("title")
    .order_by_desc("id")
    .paginate(1, 20)?;
```

`paginate(page, per_page)` requires an order and positive numbers starting at one. It returns a serializable `Page<Book>` with `items`, `page`, `per_page`, `total` and `last_page`. An empty result has zero pages. A request past the last page returns an empty list. The count and the limited SQL query run separately, so concurrent writes can change the results between reads.

Try [the second page](http://127.0.0.1:3006/api/books?page=2&per_page=1&sort=-title) in the books API. The example accepts `id`, `-id`, `title` or `-title` as sort keys and limits page sizes to 100. Pass either page parameter to request pagination metadata. Omitting both keeps the full list. Map incoming sort values to known columns in your handler.

## Relations, aggregates and transactions

For models with integer IDs, load a collection with one additional query. `with_many` returns a vector of `(parent, children)` pairs. Each parent receives a vector of matching children, empty when none match. Use unique parent IDs and scope the parent query to the authorized user.

```rust
let projects = ctx.orm.model::<Project>()
    .filter("owner_id", ctx.require_user()?.id)
    .with_many::<Task>("project_id", |p| p.id, |t| t.project_id)?;
```

An inner join returns base model rows, one per match. For example, `ctx.orm.model::<Task>().join::<Project>("project_id", "id").all()?` selects tasks with an existing project. Filters and sorting apply to the base model. Use joins for reads only.

`filter_in("id", [1, 2])` binds each value. An empty set matches no rows. Use `count()?` to count results, including zero for an empty result. The integer aggregates `sum("minutes")?`, `min("minutes")?` and `max("minutes")?` return `Option<i64>` with `None` for an empty result.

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

Returning an error rolls back both operations. Use `tx.model` throughout the closure. A query through `ctx.orm` takes a separate connection.

## Migrations

Run `zidren make migration create_books --orm` to create a numbered SQL file in `database/orm/`. Use portable SQL at the top level. Place driver-specific SQL under `database/orm/postgres/`, `mysql/`, `mariadb/` or `sqlite/` within that directory. The active driver combines its own files with shared files in numeric order. Give each selected migration a unique positive number. Create a new migration to change an applied schema.

Development applies SQLite migrations automatically. Use `zidren db migrate` for remote databases. It creates identity tables in the selected identity store before running application migrations. Local migrations in `database/migrations/` target SQLite and ORM migrations target the selected driver. These are separate operations. Production builds embed the SQL. Run the standalone executable with `db-check` to test connectivity and `migrate` to apply migrations, then start it without arguments.
