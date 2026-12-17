# SQLite and migrations

Use `ctx.db` for direct SQLite access. For portable Rust models or remote PostgreSQL, MySQL and MariaDB, see [Zidren ORM](/docs/orm.md).

## Choose a SQLite file

Leave `ZIDREN_AUTH_STORAGE` and `ZIDREN_DATABASE_URL` unset for the SQLite ORM driver. The default file is `.zidren/app.sqlite3`. Both `ctx.db` and the local ORM use the path in `ZIDREN_DB`. Set it before migration and serving. Run this in PowerShell inside a [database build](/docs/cache.md#automatic-selection). Use `state = "database"` to enable SQL explicitly.

```powershell
$env:ZIDREN_DB = "./database/app.sqlite3"
zidren db migrate
zidren db check
zidren dev
```

For an existing database, point to its file and back it up before migrating. Changing the path selects another file without copying rows.

[Unified storage](/docs/orm.md#unified-storage) uses a remote database for identity and application data. In that mode, use `ctx.orm` and place migrations in `database/orm`.

## Create a migration

```sh
zidren make migration create_projects
```

Edit the generated file before starting development.

```sql
CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);
```

## Apply changes

Run `zidren db migrate` from the project directory.

- Development applies migrations at startup. The default database lives at `.zidren/app.sqlite3`, outside the generated build and dev workspaces. Treat the database as persistent data.
- Use numbered SQL files in `database/migrations`. Zidren applies them in filename order, records checksums and rejects changes to applied files. Add a new migration to change a deployed schema. Back up the database before applying changes.

## Query from a loader

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let count: i64 = ctx.db.query_row(
        "SELECT COUNT(*) FROM projects", [], |row| row.get(0)
    )?;
    Ok(json!({ "count": count }))
}
```

Render `{data.count}` in the adjacent page. See [handlers and forms](/docs/handlers.md) for a complete write example.
