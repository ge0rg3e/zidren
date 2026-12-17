# CLI reference

## Start a project

```sh
zidren --version
zidren doctor
zidren new my-app
cd my-app
zidren dev --port 3100
```

`zidren doctor` checks the Rust toolchain. The default `minimal` template includes a counter, reusable components and a dynamic route. For accounts, SQLite tasks and JSON routes, use `zidren new dashboard --template studio`. Both commands expect a fresh directory.

## Run and inspect

| Command | Behavior |
| --- | --- |
| `zidren dev` | Start local development with [live updates](/docs/development.md) |
| `zidren dev --host 127.0.0.1 -p 3100` | Override the configured host and port for this session |
| `zidren check` | Validate routes, compile native handlers and list registered pages and APIs |
| `zidren test` | Run Rust application tests from `tests/*.rs` |
| `zidren test --browser` | Run [Playwright tests](/docs/development.md#browser-tests-with-playwright) in Chromium. Pass a filename filter, `--list` or `--watch` |
| `zidren build --static` | [Pre-render a static site](/docs/deployment.md#static-site-generation) in `dist/static/` |
| `zidren build` | Generate an optimized executable in dist/ |
| `zidren schedule list` | Validate and print [recurring job definitions](/docs/scheduler.md) |
| `zidren schedule run` | Register schedules and enqueue due jobs once |
| `zidren worker` | Run the [background worker](/docs/jobs.md#run-workers) without serving HTTP |
| `zidren worker --once` | Process at most one due job and exit |
| `zidren lsp` | Run the [language server](/docs/editors.md) over standard input and output |
| `zidren help` | List commands. Use `zidren make --help` for generator options |

With [memory state](/docs/cache.md#choose-a-driver), the web server runs the worker and schedules in the same process. Use `zidren schedule list` to inspect definitions. Separate worker commands and `schedule run` require Redis or SQL.

## Generate files

```sh
zidren make page projects
zidren make server projects
zidren make layout projects
zidren make api api/projects
zidren make api "api/projects/[id]"
zidren make component ProjectRow
zidren make mail welcome
zidren make jobs
zidren make schedule
zidren make migration create_projects
zidren make migration create_books --orm
zidren ui list
zidren ui add Panel Button Switch
zidren check
zidren build
```

Run individual commands as needed. Use `/` as the route for the project root. `make server` requires an existing page. `make api` takes the entire URL path and creates an independent `api.rs`. Use a PascalCase component name. The generators preserve existing files.

Edit SQL files before starting development. Plain migrations target `database/migrations/`. The `--orm` flag writes to `database/orm/`. See [UI kit](/docs/ui.md) for all components available through `zidren ui add`.

## Data and mail

- `zidren db check` tests the selected ORM connection without migrating.
- `zidren db seed` applies migrations and loads [test data](/docs/orm.md#seed-test-data) from `database/seed.sql`. Use `--remote` only after checking the configured database URL.
- `zidren db migrate` applies identity and application migrations using the [configured storage](/docs/orm.md#unified-storage). Database commands require [database support](/docs/cache.md#automatic-selection). Skip them for HTTP-only memory and Redis apps.
- `zidren make mail welcome` creates [an email template](/docs/mail.md#create-a-template) in `app/emails/welcome.zidren`.
- `zidren mail` reads local previews from the nearest enclosing project. From the framework root use `zidren mail examples/studio`.
- In a deployed native app, run the executable with `db-check` or `migrate`. See [deployment](/docs/deployment.md).
