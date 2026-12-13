# Zidren ORM

Use `ctx.orm` in a Rust loader, form action or JSON handler. One application build supports SQLite, PostgreSQL, MySQL and MariaDB. The server chooses the driver at startup.

## Try it locally

From the repository root, run the [books example](../examples/orm).

```sh
cd examples/orm
zidren dev
```

Open [all books](http://127.0.0.1:3006/api/books) or [available books](http://127.0.0.1:3006/api/books?available=true). The endpoint reports the active driver and matching rows. With `ZIDREN_DATABASE_URL` unset, Zidren uses the same SQLite file as `ctx.db` through a separate connection pool.

## Connect to a remote database

Create a database at your provider. Set **one** of these example URLs in the server process environment as `ZIDREN_DATABASE_URL`. Replace the placeholders and percent-encode special characters in credentials. Keep the actual value in your deployment's secret store, outside project files and browser code.

| Driver | Example URL |
| --- | --- |
| PostgreSQL | `postgresql://app:PASSWORD@db.example.com:5432/books` |
| MySQL | `mysql://app:PASSWORD@db.example.com:3306/books` |
| MariaDB | `mariadb://app:PASSWORD@db.example.com:3306/books` |

For example, in PowerShell with a connection URL already supplied through a private environment variable, run

```powershell
$env:ZIDREN_DATABASE_URL = $env:BOOKS_DATABASE_URL
zidren db check
zidren db migrate
zidren dev
```

`zidren db check` runs a connection probe without applying migrations. Set the same variable for migration and serving. A bad URL or failed connection stops startup. Remove the variable to switch back to SQLite. Changing the URL does not copy existing records.

The pool uses up to eight connections per server process and a ten-second acquisition timeout. Remote connections verify the certificate and hostname using [PostgreSQL VerifyFull](https://docs.rs/sqlx/0.9.1/sqlx/postgres/enum.PgSslMode.html#variant.VerifyFull) or [MySQL and MariaDB VerifyIdentity](https://docs.rs/sqlx/0.9.1/sqlx/mysql/enum.MySqlSslMode.html#variant.VerifyIdentity). For a private certificate authority, append `?ssl-ca=/path/to/ca.pem` with the server-local path URL-encoded. Plaintext requires explicit `?sslmode=disable` on loopback.

**Storage boundary.** Authentication, sessions, Studio tasks and existing `ctx.db` calls continue using local SQLite at `ZIDREN_DB` or `.zidren/app.sqlite3`. Keep that file persistent. When storing private records remotely, use a consistent identity store across deployments. Independent SQLite databases can assign the same numeric user ID to different people. Operations on `ctx.db` and `ctx.orm` do not share transactions.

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

## Migrations

Run `zidren make migration create_books --orm` to create a numbered SQL file in `database/orm/`. Use portable SQL at the top level. Place driver-specific SQL under `database/orm/postgres/`, `mysql/`, `mariadb/` or `sqlite/` within that directory. The active driver combines its own files with shared files in numeric order. Give each selected migration a unique positive number. Create a new migration to change an applied schema.

Development applies SQLite migrations automatically. Use `zidren db migrate` for remote databases. It applies local migrations in `database/migrations/` to SQLite and ORM migrations to the selected database. These are separate operations. Production builds embed the SQL. Run the standalone executable with `db-check` to test connectivity and `migrate` to apply migrations, then start it without arguments.

## Verify the drivers

After running `zidren db migrate` inside `examples/orm`, run `python tests/orm.py` from the repository root. This uses a temporary SQLite file. Set `ZIDREN_ORM_DEMO_TEST_URL` to run the example against a dedicated empty server database. For the Rust CRUD suite, use a separate empty database in `ZIDREN_ORM_TEST_URL` and run `cargo test --release -p zidren-actions remote_models_and_migrations -- --ignored`. Both remote tests create persistent test tables.
