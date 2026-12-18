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

## Upgrade the CLI or project

| Command | Scope |
| --- | --- |
| `zidren upgrade --cli --check` | Compare the installed executable with the latest GitHub Release |
| `zidren upgrade --cli` | Download and verify the [platform binary](/docs/installation.md#update-the-cli) when a newer release is available |
| `zidren upgrade --cli --dry-run` | Show the proposed CLI update without installing it |
| `zidren upgrade --check` | Validate the project and report pending configuration changes |
| `zidren upgrade --dry-run` | Preview the project changes |
| `zidren upgrade` | Update `zidren.toml` and save a configuration backup |
| `zidren upgrade --rollback` | Restore the previous configuration if the file has no newer edits |

A CLI update leaves your project's [Vercel workflow](/docs/serverless/vercel.md#what-gets-built), Cargo dependencies and deployed binaries unchanged.

## Interactive setup

Run `zidren new` for prompts, or `zidren new notes --interactive` to supply the directory up front. The minimal template starts with a small site. Studio includes accounts and SQLite. You can also choose the development port and the default prefetch behavior. Existing scripts can keep using `zidren new notes`.

## Run and inspect

| Command | Behavior |
| --- | --- |
| `zidren dev` | Start local development with [live updates](/docs/development.md) |
| `zidren dev --host 127.0.0.1 -p 3100` | Override the configured host and port for this session |
| `zidren check` | Validate routes, compile native handlers and list registered pages and APIs |
| `zidren test` | Run Rust application tests from `tests/*.rs` |
| `zidren test --browser` | Run [Playwright tests](/docs/development.md#browser-tests-with-playwright) in Chromium. Pass a filename filter, `--list` or `--watch` |
| `zidren deploy` | [Build a native executable and keep the previous release](/docs/deployment/native.md) |
| `zidren deploy --docker` | [Export a Docker build context](/docs/deployment/docker.md) |
| `zidren build --static` | [Pre-render a static site](/docs/deployment/static.md) in `dist/static/` |
| `zidren preview` | [Serve a static export locally](/docs/cli.md#preview-and-analyze-a-build) |
| `zidren analyze` | Inspect output sizes |
| `zidren plugin docs` | Run a [configured command](/docs/cli.md#command-plugins) |
| `zidren build` | Generate an optimized executable in dist/ |
| `zidren schedule list` | Validate and print [recurring job definitions](/docs/scheduler.md) |
| `zidren schedule run` | Register schedules and enqueue due jobs once |
| `zidren worker` | Run the [background worker](/docs/jobs.md#run-workers) without serving HTTP |
| `zidren worker --once` | Process at most one due job and exit |
| `zidren lsp` | Run the [language server](/docs/editors.md) over standard input and output |
| `zidren help` | List commands. Use `zidren make --help` for generator options |

With [memory state](/docs/cache.md#choose-a-driver), the web server runs the worker and schedules in the same process. Use `zidren schedule list` to inspect definitions. Separate worker commands and `schedule run` require Redis or SQL.

## Serverless deployment

Run one of these commands from the application root. The CLI writes files locally. The provider CLI or the configured workflow publishes them.

| Command | Result |
| --- | --- |
| `zidren deploy --target vercel --init --prebuilt` | [Manual GitHub Actions workflow](/docs/serverless/vercel.md#deploy-directly-from-github-actions) and `vercel.json` |
| `zidren deploy --target vercel --init` | [Vercel Git import](/docs/serverless/vercel.md#import-a-git-repository-into-vercel) configuration |
| `zidren deploy --target vercel --prebuilt` | [Build Output](/docs/serverless/vercel.md#prebuild-locally-and-reuse-the-rust-backend) in `dist/vercel-prebuilt/.vercel/output/` |
| `zidren deploy --target vercel` | [Source package](/docs/serverless/vercel.md#publish-a-local-package) in `dist/vercel/` |

Use `--rollback` on a local package command to swap the last two exports. See [serverless limitations](/docs/serverless.md#what-changes-on-serverless) for the differences between these targets and a native server.

## Preview and analyze a build

```sh
zidren new notes
cd notes
zidren build --static
zidren analyze
zidren preview --port 4173
```

Open [the preview](http://127.0.0.1:4173/). Preview binds to loopback and serves the files in `dist/static`, including directory indexes and a custom 404. Rebuild after edits. Analyze lists file sizes, the approximate inline style and script bytes in HTML files, and the total size before compression. Pass another directory such as `zidren analyze dist` to include the standalone binary.

## Command plugins

Add trusted programs to `zidren.toml`. This example assumes a Rust documentation generator and two Python scripts in the project. Each array starts with the executable followed by individual arguments. Run a named plugin with `zidren plugin docs`. Additional command-line arguments are forwarded. The process receives its name in `ZIDREN_PLUGIN` and runs in the project directory.

```toml
[plugins]
docs = ["cargo", "run", "--manifest-path", "tools/sitegen/Cargo.toml", "--", "generate"]
before_build = ["python", "scripts/prepare.py"]
after_build = ["python", "scripts/verify.py"]
```

The two build hooks run automatically around `zidren build` and `zidren build --static`. A failed hook stops the command. Review the project configuration and scripts before building an unfamiliar checkout.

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
