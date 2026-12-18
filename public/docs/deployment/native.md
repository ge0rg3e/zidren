# Native executable

## Build and run

Run `zidren deploy` in the project directory to compile for the current machine and keep one previous release. Deploy `dist/zidren-app` (Windows uses `dist/zidren-app.exe`) to a compatible system. Apps with database support use a persistent SQLite file by default. Set an absolute `ZIDREN_DB` path for local storage or choose [unified storage](/docs/orm.md#unified-storage) with a remote database. Keep secrets and databases outside `public/`.

```sh
zidren check
zidren deploy
./dist/zidren-app migrate
./dist/zidren-app db-check
./dist/zidren-app
```

Skip both database commands for static projects and [HTTP-only builds](/docs/cache.md#automatic-selection) with memory or Redis. For a remote database set `ZIDREN_DATABASE_URL` in the environment for migration, checks and serving. The application reads credentials at startup. See [configuration](/docs/configuration.md).

## Migrations and rollback

For a database app you can use `zidren deploy --migrate` to run migrations from the project directory before replacing the executable. Back up your database first. If compilation or migration fails, the current executable stays in place. Use `zidren deploy --rollback` to swap the current and previous executables. Check schema compatibility before rolling back. Rollback leaves the database unchanged. The separate `zidren build` command overwrites the current executable without saving a backup.

Restart your service after replacing the executable. Use the same [environment and storage settings](/docs/deployment.md#environment-and-storage) for the web process and any [workers](/docs/deployment.md#workers).
