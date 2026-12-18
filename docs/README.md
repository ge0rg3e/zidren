# Zidren documentation

- [Markdown, navigation, islands, realtime routes and application tools](application-tools.md)

- [Component syntax, routing and client state](components.md)
- [Call local and external JSON APIs with `http()`](requests.md#http-client)
- [Load reactive data and call typed Rust functions](requests.md#choose-a-request-binding)
- [Shared state, resources, typed server calls, validation and middleware](launch.md)
- [Rust handlers, forms, sessions and deployment](full-stack.md)
- [Mail, dynamic email templates, the local inbox and SMTP](mail.md)
- [Cache API, server state drivers and database-free HTTP handlers](cache.md)
- [Recurring jobs, timing rules and worker coordination](scheduler.md)
- [Background jobs, delayed execution, workers and retries](jobs.md)
- [Private storage, file uploads, image processing and temporary links](storage.md)
- [Stripe payments, trials, organization billing and plan limits](payments.md)
- [Built-in authentication, social providers and Rust server API](auth.md)
- [Organizations, roles, email invitations and teams](organizations.md)
- [Zidren ORM and remote databases](orm.md)
- [Brand assets](../brand/)

## Deploy

- [Overview](deployment.md)
- [Docker](deployment.md#docker)
- [Native executable](deployment.md#build-and-run)
- [Static hosting](deployment.md#static-site-generation)

## Serverless deploy

- [Overview and feature limitations](serverless/README.md)
- [Vercel with GitHub Actions](serverless/vercel.md#deploy-directly-from-github-actions)
- [Vercel Git import](serverless/vercel.md#import-a-git-repository-into-vercel)
- [Local prebuild](serverless/vercel.md#prebuild-locally-and-reuse-the-rust-backend)
- [Dynamic pages and request parameters](serverless/vercel.md#dynamic-pages)
- [When Rust recompiles](serverless/vercel.md#when-rust-recompiles)

## Installation

Follow the [quickstart](../README.md#try-a-working-app) to install a prebuilt CLI. The installers verify SHA-256 and replace `zidren` in Cargo's bin directory. Set `ZIDREN_VERSION` to an exact version without the leading `v` to pin a release. Rerun the installer for binary updates. To build from source, run `cargo install zidren --locked` or `cargo install --locked --path crates/zidren-cli` from a local checkout.

## Development server

Open [localhost:3000](http://127.0.0.1:3000/). Edit `app/routes/page.zidren` and save. The dev server updates open pages and displays diagnostics in the browser. Saving Rust, SQL migrations or zidren.toml rebuilds and restarts the server. A failed rebuild leaves the previous server running and reports diagnostics in open tabs. The first build needs to succeed before a tab can connect. Restarting clears in-memory jobs and cache. The listening address stays fixed until you rerun the command. To use another port, run `zidren dev --port 3100`.

The optional [Chrome extension](../extensions/zidren-devtools/README.md) adds a **Zidren** tab to F12. Explore the component and DOM tree, inspect props and events, and edit reactive state on interactive development pages.

For syntax highlighting, completion and compiler diagnostics as you type, [set up Zed, VS Code or another LSP client](editors.md).

## Upgrade a project

Run `zidren upgrade --dry-run` inside the application to validate templates and Rust handlers and preview the changes. Run `zidren upgrade` to update `zidren_version` in `zidren.toml`. In CI, `zidren upgrade --check` exits nonzero for invalid projects or pending migrations. `--version 0.4.6` requires that exact CLI. New applications record the version automatically.

The last configuration backup lives in `.zidren/upgrade.toml`. Use `zidren upgrade --rollback` before editing the upgraded file. Rollback restores only the configuration. Database migrations and CLI installation are separate operations.

Use `zidren upgrade --cli --check` to check crates.io for a newer CLI. Run `zidren upgrade --cli` to install it or `zidren upgrade --cli --version 0.3.0` to select a published version. The CLI refuses downgrades. Run `zidren upgrade` inside each project afterwards.

To compare the running CLI with a trusted source checkout use `zidren upgrade --cli /path/to/zidren --check`. Omit `--check` to rebuild and install the checkout with Cargo. This also supports unreleased changes with the same version. For an older CLI, follow the [installation instructions](../README.md#get-started).

Maintainers can follow the [release guide](releases.md) to verify and publish packages.

### Upgrading from 0.2

For an unversioned 0.2 project use `zidren upgrade --from 0.2.0` to preserve native navigation unless you already chose a navigation setting. Without `--from`, unversioned projects keep the current defaults.

Reinstall the CLI from this checkout and verify that `zidren --version` prints `zidren 0.4.6`. Restart the dev server and rebuild standalone apps. For apps using authentication, run the new binary's `migrate` command before serving requests.

- Hybrid and client pages use [client navigation](components.md#client-side-navigation) by default. Set `navigation = false` in `zidren.toml` to keep native links and GET forms.
- Remove the standalone `zidren-auth-client` dependency. Use [built-in authentication](auth.md) through `auth.session`, `auth.providers`, form actions and `ctx.auth()` in Rust.
- For Rust integrations matching runtime operations exhaustively, handle `Op::Poll(name, interval_ms)` immediately after its resource declaration.
- For Rust integrations that construct runtime operations directly, replace tuple `Op::Each` and `Op::KeyedEach` with `Op::Each { list, name, index: None, key, body, empty: vec![] }`. Use `None` for positional lists or `Some((site, expr))` for keyed lists. Existing template loops keep their syntax.

## Deploy an application

Run `zidren deploy` in your project to prepare a native release in `dist/`. Use `zidren deploy --docker` to export a Linux build context or `zidren deploy --image my-app:v1` to build an image locally. See [deployment and rollback](deployment.md) for migrations, persistent storage and startup commands.

## A first component

```svelte
<script>
  let mut seats = 3
  let total = derived(seats * 8)
</script>

<button onclick={() => seats += 1}>Add a seat</button>
<p>{seats} seats · ${total} per month</p>
```

## Choose how a page renders

Set `render = "server"`, `"client"` or `"hybrid"` in `zidren.toml`. Hybrid is the default. Override it in any `page.zidren` with `<zidren:options render="client" />`. See [rendering modes](components.md#rendering-modes), [page metadata](components.md#page-metadata) and [external layout scripts](components.md#external-layout-scripts).

## Navigate without a page reload

Write ordinary links such as `<a href="/pricing">Pricing</a>`. The browser requests the next page from the Rust server, switches styles and updates the URL. Add `data-reload` to a link to force a full load.

Internal links and [GET forms and URL filters](components.md#url-filters) work in place by default. Set `navigation = false` in `zidren.toml` for native navigation throughout the project. See [navigation behavior](components.md#client-side-navigation).

## Run the demos

Run `zidren dev` from any example directory. Use separate terminals to run multiple demos.

| Directory | Local page | Try it |
| --- | --- | --- |
| [Accounts](../examples/auth) | [Sign in](http://127.0.0.1:3007/) | Register and sign in using only built-in Zidren forms |
| [Mail](../examples/mail) | [Email previews](http://127.0.0.1:3022/) | Create [email templates](mail.md) with dynamic props and send from an action or worker |
| [Cache and server state](../examples/state) | [Cache playground](http://127.0.0.1:3021/) | [Choose RAM, Redis or SQL](cache.md) and watch a scheduled sample expire |
| [Task scheduling](../examples/scheduler) | [Scheduler](http://127.0.0.1:3019/) | [Schedule recurring jobs](scheduler.md) and watch the next run and job count change |
| [Background jobs](../examples/jobs) | [Text analyzer](http://127.0.0.1:3018/) | [Queue a task](jobs.md), simulate automatic retries and follow progress in place |
| [Storage](../examples/storage) | [File library](http://127.0.0.1:3017/) | [Upload files](storage.md), resize images and revoke temporary links |
| [Stripe billing](../examples/billing) | [Billing demo](http://localhost:3016/) | [Configure Checkout and subscriptions](payments.md) and handle signed webhook receipts |
| [Live search](../examples/launch/app/routes/people/page.zidren) | [Launch team](http://127.0.0.1:3015/people) | Filter JSON records with a debounced GET and render loading, error and empty states |
| [Launch](../examples/launch) | [Launch planner](http://127.0.0.1:3015/) | Share seats across routes, request a quote from Rust and validate the brief without reloading |
| [Playground](../examples/playground) | [Release checklist](http://127.0.0.1:3000/list) | Add and reorder items while keeping the checked rows intact |
| [Catalog](../examples/catalog) | [App directory](http://127.0.0.1:3005/) | Search for a team tool, select multiple categories and share the resulting URL |
| [Rendering](../examples/rendering) | [Rendering modes](http://127.0.0.1:3003/) | Compare the same estimate in hybrid, client and server modes |
| [Playground](../examples/playground) | [Navigation](http://127.0.0.1:3000/guide/routing) | Open the calculator, then go back to restore the scroll position |
| [Playground](../examples/playground) | [Calculator](http://127.0.0.1:3000/pricing) | Change seat counts and billing cycles independently |
| [Playground](../examples/playground) | [Interface kit](http://127.0.0.1:3000/ui) | Toggle switches, dismiss a notice and inspect component source |
| [Playground](../examples/playground) | [Digest builder](http://127.0.0.1:3000/preferences) | Pick sections and audiences, edit the preview and reset the form |
| [Studio](../examples/studio) | [Daymark](http://127.0.0.1:3001/) | Try a private guest workspace or register to save tasks across sessions |
| [ORM](../examples/orm) | [Books API](http://127.0.0.1:3006/api/books?page=1&per_page=1&sort=-title) | Filter, sort and [paginate records](orm.md#sort-and-paginate) on SQLite, PostgreSQL, MySQL or MariaDB |

Studio includes Rust handlers, registration, email verification, password recovery, session cookies and a SQLite task manager. Choose **Try the live demo**, then open `/api/tasks?status=open` in the same browser to see your tasks through the [JSON API](full-stack.md#json-api-routes). Run `zidren mail` in the app directory to see local codes. The initial Rust build can take a few minutes. In a fresh directory, create your own copy with

```sh
zidren new dashboard --template studio
cd dashboard
zidren dev
```

New projects default to port 3000. Guest tasks are removed on sign-out. Use sample data and a unique test password. Zidren is pre-release and has not undergone a production security audit.

## Project tools

```sh
zidren make page projects
zidren make server projects
zidren make api api/projects
zidren make layout projects
zidren make component ProjectRow
zidren make mail welcome
zidren make migration create_projects
zidren make migration create_books --orm
zidren make test projects
zidren test
zidren ui list
zidren ui add Panel Button Switch
zidren check
zidren build
```

The generators preserve existing files. Edit the new SQL migration before starting development or applying it with `zidren db migrate`.

## Test an application

Run `zidren test` in a project or `zidren test --watch` while editing. New projects include Rust tests in `tests/`. See [testing](testing.md) for HTTP assertions, isolated SQLite databases, forms, sessions and email previews.

## Build and run

Run `zidren build` inside the project. Deploy `dist/zidren-app` (Windows uses `dist/zidren-app.exe`) to a compatible system. HTTP handlers generated with `HttpContext` run without SQL unless the project adds database features. [Choose memory, Redis or SQL](cache.md) for caching, jobs and schedules in `zidren.toml`. Memory runs jobs inside the server. With Redis or SQL, run a separate `zidren-app worker` process for jobs.

Database applications use persistent SQLite by default. Keep the same working directory or specify an absolute `ZIDREN_DB` path. You can also [store authentication and application data together](orm.md#unified-storage) on PostgreSQL, MySQL or MariaDB. Run the executable with the `migrate` argument before serving, then run it without arguments. Never put the database or secrets under `public/`.

If you construct `zidren::Config` directly in Rust, add `state: None` to existing struct literals for automatic selection. Existing TOML files can omit the option.

### Production assets

`zidren build` minifies the runtime and component styles, compacts template indentation and optimizes JavaScript and CSS in `public/`. With native navigation, static pages load no client runtime. Interactive pages load the bindings module or the version with form actions. With client-side navigation, hybrid and client routes share a cached module. Server routes skip the runtime. Each route includes styles from its own template, its layouts and their component dependencies. Identical stylesheets share a URL. Generated assets use content hashes and a one-year immutable cache. Component CSS with relative URLs stays inline to preserve the base path.

The executable serves precompressed static assets to clients that accept gzip when compression reduces the size. `zidren dev` keeps sources readable. The optimizers are part of the CLI and run at build time.

## Verify a checkout

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

With the current CLI, Playwright for Python and Chromium installed, run `python tests/rendering.py` to check all three modes, metadata and script loading in development and standalone builds.

Run `python tests/lsp.py` to exercise the installed CLI over stdio. Build the Catalog with `zidren build` inside `examples/catalog`, then run `python tests/catalog.py` from the repository root to verify filtering and history in Chromium with JavaScript enabled and disabled.

After installing the current CLI, run `python tests/smoke.py` to verify scaffolding, live compilation, recovery and standalone rendering. Build the Studio example with `zidren build` from `examples/studio`, then run `python tests/studio.py` from the repository root to verify migrations, form validation, account isolation and persistence in a temporary directory.

Run `python tests/http_client.py --release` for HTTP methods, external CORS, timeouts and CSRF. Run `python tests/requests.py` to check reactive URLs, cancellation and scoped await branches in development. Build `examples/launch` and run `python tests/launch.py` against the optimized executable with a disposable SQLite database.

Run `python tests/api.py` against the Studio build to verify JSON requests, validation, access controls and changes shared with page actions.

Build the Playground example from `examples/playground` with `zidren build`. With Playwright for Python and Chromium installed, run `python tests/reactivity.py` from the repository root to verify independent updates in development and production. Run `python tests/navigation.py` to check history traversal, route styles and session changes in both demos. The command `python tests/studio_browser.py` verifies that actions update the current page without navigation. After running `zidren dev` in `examples/studio` at least once with the current CLI, use `python tests/recovery.py` to exercise the development binary and local mail in a disposable project.
