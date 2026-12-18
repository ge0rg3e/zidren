# Zidren 0.3.0

# Introduction

Zidren is an experimental full-stack Rust framework with single-file components. Choose server, client or hybrid rendering for each page. Write the UI in `.zidren`, keep Rust handlers in a neighboring `server.rs`, and ship the server and assets as one executable. Interactive components generate browser JavaScript. Hybrid and client pages use client-side navigation by default. Server-only pages skip the Zidren runtime.

Browse the [feature index](/docs/features.md) to find a specific capability and its guide.

## Build your first app

1. [Install the CLI](/docs/installation.md) and create a project.
2. [Create a page](/docs/pages.md) that reads a name from the URL.
3. [Extract a component](/docs/components.md) and pass it content.
4. [Add state](/docs/state.md) for interactions in the browser.
5. [Save notes](/docs/handlers.md) with a form, a Rust handler and SQLite.
6. [Call Rust from a component](/docs/requests.md) and [expose JSON](/docs/api.md) with typed handlers.
7. [Define a model](/docs/orm.md) and choose SQLite, PostgreSQL, MySQL or MariaDB.

## Project structure

```text
my-app/
  zidren.toml                 # Project name and port
  public/                     # Assets served from /
  app/
    middleware.rs             # Optional request checks
    lib.rs                    # Shared Rust code imported via crate::app
    routes/
      layout.zidren           # Shared shell
      page.zidren             # GET /
      server.rs               # Optional loader and actions
      api/books/api.rs        # JSON endpoint at /api/books
    components/
      Notice.zidren           # Reusable UI
  database/migrations/        # Local SQLite migrations
  database/orm/               # Migrations for the active ORM driver
```

## Choose a starting point

Use the default template for a site or a small app. For authentication and persistent tasks, start with [Studio](/docs/authentication.md). Zidren is in preview and has not undergone a production security audit.

Working with an AI assistant? See the [AI guide](/docs/ai.md) for a single Markdown file with the entire manual.

# Feature index

Use this index to find a working example or jump to the relevant reference. Press **Ctrl K** or **Command K** to search the manual by feature, file or command.

## Development tools and rendering

- [Interactive project setup](/docs/cli.md#interactive-setup), [static preview and build analysis](/docs/cli.md#preview-and-analyze-a-build) and [command plugins](/docs/cli.md#command-plugins).
- [Markdown pages](/docs/pages.md#markdown-pages), [typed routes](/docs/routing.md#typed-routes-and-link-checks) and [VS Code completions](/docs/editors.md#route-completions).
- [Link prefetching](/docs/navigation.md#link-prefetching), [view transitions](/docs/navigation.md#view-transitions), [loading states](/docs/navigation.md#loading-states) and [nested error pages](/docs/routing.md#custom-error-pages).
- [Hybrid rendering and ISR](/docs/deployment.md#prerendering-and-regeneration), [lazy hydration](/docs/components.md#islands-and-deferred-javascript) and [route code splitting](/docs/deployment.md#route-code-splitting).
- [Native WebSockets and SSE](/docs/realtime.md) with reactive page bindings and Rust handlers, [streaming HTML](/docs/realtime.md#streaming-html), [OpenAPI and Swagger UI](/docs/api.md#openapi-and-swagger-ui) and [declarative form validation](/docs/handlers.md#declarative-validation).

## Build an interface

- [Server, client and hybrid rendering](/docs/pages.md#rendering-modes) with per-page overrides, HTML output and JavaScript requirements.
- [Native SEO](/docs/seo.md) with canonical URLs, Open Graph, Twitter Cards, sitemap.xml and robots.txt.
- [Page metadata](/docs/pages.md#page-metadata) with dynamic titles, descriptions and Markdown links.
- [Components, props and slots](/docs/components.md) and [six editable UI components](/docs/ui.md).
- [Error boundaries](/docs/components.md#error-boundaries) to recover from a failed component while keeping the rest of the page usable.
- [Responsive images](/docs/components.md#responsive-images) with automatic resizing, AVIF, WebP and browser-selected widths.
- [Scoped styles](/docs/styles.md) with global selectors, route stylesheets and external CSS.
- [Reactive state](/docs/state.md) with derived values, events, two-way bindings and [keyed lists](/docs/state.md#keyed-lists).
- [Mutable lists](/docs/state.md#mutable-lists), [keyboard shortcuts](/docs/state.md#keyboard-shortcuts-and-event-modifiers) and [checkbox groups](/docs/state.md#radio-buttons-and-checkbox-groups).
- [Stores, context and lifecycle hooks](/docs/stores.md) with a shared seat picker.

## Route requests

- [File-based routing](/docs/routing.md) with dynamic parameters, nested layouts, custom errors and external scripts.
- [Route groups](/docs/routing.md#route-groups) for shared layouts without extra URL segments.
- [Translations and multilingual routes](/docs/routing.md#translations-and-multilingual-routes) with TOML dictionaries and locale-aware navigation.
- [Client navigation](/docs/navigation.md) with history, focus, scroll restoration and native links.
- [URL filters](/docs/navigation.md#url-filters) with GET forms, search terms and repeated query values.
- [Rust loaders and form actions](/docs/handlers.md) with in-place updates, validation, [redirects and one-time notices](/docs/handlers.md#redirect-after-an-action).
- [HTTP client](/docs/requests.md#http-client) for local and external JSON APIs with GET, POST, PUT, PATCH and DELETE.
- [Live search](/docs/requests.md#live-search) with URL parameters, debounce, caching and [await blocks](/docs/requests.md#await-a-response).
- [Requests and server functions](/docs/requests.md) with loading states, caching, invalidation and typed POST arguments.
- [Field validation](/docs/handlers.md#field-validation) for individual and repeated values.
- [Middleware](/docs/middleware.md) with role checks and per-peer request limits.
- [JSON API routes](/docs/api.md) with typed request bodies, status codes and session checks.

## Store data and manage accounts

- [Mail and email templates](/docs/mail.md) with dynamic props, a local preview, SMTP and background delivery.
- [Cache and server state](/docs/cache.md) with expiring JSON values and a choice of RAM, Redis or SQL for jobs and schedules.
- [Task scheduling](/docs/scheduler.md) with fixed intervals, daily and weekly UTC times and overlap prevention.
- [Background jobs](/docs/jobs.md) with delayed execution, automatic retries, cancellation and [live status](/docs/jobs.md#live-status).
- [Storage](/docs/storage.md) with private uploads, image resizing, expiring links and local disk, S3, R2 or MinIO.
- [Payments](/docs/payments.md) through [Stripe](/docs/payments/stripe.md) with Checkout, trials, plan limits, organization billing, subscription changes and signed webhooks.
- [Request context](/docs/context.md) for shared Rust code, query parameters, identity and response helpers.
- [Local SQLite](/docs/database.md) with file paths, parameterized SQL and migrations.
- [Zidren ORM](/docs/orm.md) with models, CRUD, connection pools and [remote PostgreSQL, MySQL and MariaDB](/docs/orm.md#remote-postgresql-mysql-and-mariadb).
- [Database seeding](/docs/orm.md#seed-test-data) with repeatable SQL for test environments.
- [Pagination](/docs/orm.md#sort-and-paginate), [relations and transactions](/docs/orm.md#relations-aggregates-and-transactions) and [unified identity storage](/docs/orm.md#unified-storage).
- [Authentication](/docs/authentication.md) with built-in forms and a Rust server API, [email and password](/docs/authentication/email-password.md), seven social providers and [custom issuers](/docs/authentication/oidc.md).
- [Passkeys (WebAuthn)](/docs/authentication/passkeys.md) for passwordless sign-in and [two-factor authentication](/docs/authentication/two-factor.md) with authenticator apps and recovery codes.
- [Organizations and teams](/docs/authentication/organizations.md) with invitation codes, roles, [ownership transfer](/docs/authentication/organizations.md#transfer-ownership), membership checks in Rust and an [audit log](/docs/authentication/organizations.md#audit-log).
- [Email verification and password recovery](/docs/sessions.md#email-and-recovery) with the local inbox and [SMTP delivery](/docs/sessions.md#production-mail).

## Develop and deploy

- [CLI reference](/docs/cli.md) for templates, generators, the database and builds.
- [Project configuration](/docs/configuration.md) for rendering defaults, ports and environment variables.
- [Editor support](/docs/editors.md) for Zed, VS Code and other language server clients.
- [Development](/docs/development.md) for live updates, diagnostics and troubleshooting.
- [Browser tests with Playwright](/docs/development.md#browser-tests-with-playwright) using `zidren test --browser`.
- [Static site generation (SSG)](/docs/deployment.md#static-site-generation) with HTML, responsive images and pre-rendered dynamic paths.
- [Deployment](/docs/deployment.md) for standalone binaries, migration commands, minification, compression and caching.
- [AI guide](/docs/ai.md) for Markdown exports and llms.txt.

# Installation

Install the prebuilt CLI for Linux, macOS or Windows. Install stable Rust, Cargo and your platform's native build tools on the machine that compiles Rust applications.

## Install the CLI

For [releases with prebuilt binaries](https://github.com/zidren-lab/zidren/releases), the installer checks SHA-256 and replaces the Zidren executable in Cargo's bin directory. On Linux and macOS (x64 or ARM64), run

```sh
curl -fsSL https://zidren.org/install.sh | sh
```

On Windows x64, open PowerShell and run

```powershell
irm https://zidren.org/install.ps1 | iex
```

To pin a release, set `ZIDREN_VERSION` without the leading `v` before running the installer. Check the release assets for your platform if a download fails.

## Update the CLI

From any directory, check the installed version against the [latest GitHub Release](https://github.com/zidren-lab/zidren/releases/latest). Run the second command to install an available update.

```sh
zidren upgrade --cli --check
zidren upgrade --cli
```

The check exits with a nonzero status when an upgrade is available or the check fails. The installer uses curl, verifies the platform binary against its SHA-256 file and refuses downgrades. If the installed version matches the release, the command skips the binary download.

Use `zidren upgrade --cli --version 0.4.8` to select that exact release. The updater installs into `$CARGO_INSTALL_ROOT/bin` when configured. Otherwise it uses `$CARGO_HOME/bin` or `~/.cargo/bin`. Check `command -v zidren` or `Get-Command zidren` if a different executable still runs.

## Verify the installation

```sh
zidren --version
zidren doctor
```

The installer uses `$CARGO_HOME/bin` or `~/.cargo/bin` by default. On Windows the default is `$HOME\.cargo\bin`. Add this directory to your PATH if the command is missing. A failed checksum check leaves the installed executable in place.

The downloaded CLI can generate a site without compiling the CLI itself. Native applications and serverless Rust functions still need a Rust toolchain on the machine that builds them. With [GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) that machine is the runner. See [when Rust recompiles](/docs/serverless/vercel.md#when-rust-recompiles) for the cache rules.

## Create an app

```sh
zidren new my-app
cd my-app
zidren dev
```

Open [localhost:3000](http://127.0.0.1:3000/). Edit `app/routes/page.zidren` and save. The dev server updates open pages and displays diagnostics in the browser. Restart it after editing Rust or migrations. To use another port, run `zidren dev --port 3100`.

## Try a counter

Replace the contents of `app/routes/page.zidren` with this example. Each click adds one seat and updates the total.

```zidren
<script>
  let mut seats = 3
  let total = derived(seats * 8)
</script>

<button onclick={() => seats += 1}>Add a seat</button>
<p>{seats} seats · ${total} per month</p>
```

## Verify the app

Run `zidren check` in another terminal in the app directory. Visit the page and check that three seats cost 24 and four seats cost 32.

For code completion and diagnostics as you type, [configure your editor](/docs/editors.md).

# Editor support

Zed and VS Code use the same Rust language server. [Install the CLI](/docs/installation.md#install-the-cli), then check that the editor's terminal can find the command.

```sh
zidren --version
zidren lsp --help
```

The editor starts the server automatically. You can edit a component without running `zidren dev`.

Inside `{#each items as item, i}`, completion suggests both `item` and `i`. Hover over either name or use **Go to Definition** to find its declaration. These names leave scope at `{:else}` or `{/each}`.

Type `http("api").` in a declaration to complete `get`. In an event handler the editor also suggests `post`, `put`, `patch` and `delete`. For a named client such as `let api = http("api/preview")`, type `api.` to see methods and request state. The VS Code snippet `zhttp` creates a client.

Type `people.` after declaring a resource named `people` to see its fields and methods. Inside `{#await}`, use **Go to Definition** on a result or error to locate its branch. The VS Code snippets `zresource` and `zawait` insert a reactive GET and a response block.

With `let quote = server("/api/estimate")`, type `quote.` in a click handler. If the local Rust function takes `seats: i64`, selecting `call` inserts `call(seats)`. Declare the `seats` binding first. Hover over `call` to see the expected argument names and types.

Type `quote.data.` to see the fields of the serialized result. Completion also works on `{:then}` bindings and list items from a typed GET. In the Launch team directory, type `person.` inside the loop to see `id`, `name` and `team`. The language server reads saved `api.rs` files. After changing Rust code, save the template to refresh the index if the editor does not watch Rust files.

Type `class:` inside an HTML tag to see local bindings. Choose a boolean binding for a shorthand directive such as `class:active`. In VS Code, `zclass` inserts an explicit class condition.

## Zed

1. Open the Extensions view and choose **Install Dev Extension**.
2. Select the `editors/zed` directory containing `extension.toml`. Zed builds the extension from source. See [Zed's development setup](https://zed.dev/docs/extensions/developing-extensions) for build prerequisites.
3. Open an example folder and a `.zidren` file. The language indicator should read **Zidren**. Reopen the project if it was open during installation and completions are missing.

The extension uses the pinned Svelte Tree-sitter grammar to recognize tags, blocks and interpolations. Zidren supplies its own highlighting, indentation, brackets and outline rules. It uses Rust highlighting for expressions and the script block, and CSS highlighting for styles. The Zidren compiler handles diagnostics. Applications need no Svelte packages.

## VS Code

Build the extension package from the repository root with Node.js and npm installed.

```sh
cd editors/vscode
npm ci
npm test
npm run package
```

In VS Code, run **Extensions: Install from VSIX…** and choose the generated `zidren-*.vsix` in that directory. Open a `.zidren` file and try `zelseif` for a conditional with three branches or `zeachindex` for a numbered list with an empty branch. Other snippets include `zstate`, `zif`, `zeach`, `zhead` and `zform`. Use `zprop` for a default, `zbind` for a mutable prop, `zgroup` for a checkbox group and `zslot` with `zfragment` for named slots.

## Route completions

Start the language server with `zidren lsp`. In a Zidren template, type `href="` to see page paths or `prefetch="` to choose `hover`, `viewport` or `none`. Replace dynamic segments like `[id]` with a concrete value before following the link. See [typed routes](/docs/routing.md#typed-routes-and-link-checks).

## Realtime completions

With the development language server, type `chat.` after declaring `let chat = websocket("/socket")`. The editor suggests `connected`, `loading`, `data`, `error` and `send`. An [SSE binding](/docs/realtime.md#connection-state) offers the four state fields only.

## Try it

Open `app/routes/pricing/page.zidren` in the Playground project.

- Hover over `Plan` to see its props. Use **Go to Definition** on the tag to open the component, or on `company` to jump to its declaration.
- Remove the `rate` attribute from one `Plan` and request completion inside the opening tag. The server suggests the missing prop. Undo the edit.
- Replace `{company}` with `{unknown}` in the heading. The compiler reports the unknown name before you save. Undo to clear the error.

The server finds the nearest `zidren.toml` and reads component signatures recursively under `app/components`. Unsaved changes in open files take precedence. It reports the first compiler error per file and provides symbols for script declarations. Completions include bindings, handlers, components, props, directives, route parameters after `params.` and form fields after `form.`. Use Rust tooling for `server.rs`.

## Other editors

Configure an LSP client with the command `zidren`, a single argument `lsp`, language ID `zidren` and file pattern `*.zidren`. Use standard input and output, full document synchronization and UTF-16 positions. The server accepts local file URIs. The editor supplies syntax coloring separately.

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

Put top-level keys such as `openapi` and `strict_links` before the first TOML table header.

## Environment variables

Put `NAME=value` pairs in `.env` in the project root and restart Zidren after editing them.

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

# Development

## Live updates

Run `zidren dev` and open the printed URL. On a hybrid or client page, edit a heading or scoped style and save. Zidren compiles the change and updates the open document. It waits for pending actions, preserves scroll and tries to restore focus to the active element.

The browser shows a diagnostic over the last working page if a template fails to compile. Fix the file and save to clear the error. Try changing a binding to `{unknown}` and back in the [counter](/docs/installation.md#try-a-counter).

## When to restart

| Change | Next step |
| --- | --- |
| Component, page or layout | Save the .zidren file. Reload manually on a server-only page |
| External script | Reload the document to run the new code |
| Rust handlers, middleware, shared Rust, port or environment | Restart `zidren dev` |
| SQL migration | Restart for SQLite. Run `zidren db migrate` explicitly for a remote schema |
| Production code or public files | Run `zidren build` again and deploy the new executable |

## Troubleshooting

- **A form reloads the document.** Check the page mode, JavaScript availability and `action={actions.name}`. An enhanced POST works independently of the navigation setting. GET forms use [client navigation](/docs/navigation.md) by default. Check for `data-reload` or `navigation = false`.
- **Drafts move to another row.** Use a unique, stable [key](/docs/state.md#keyed-lists) for each record.
- **No local emails.** Request a new code in loopback development, then run `zidren mail` inside the app or specify its directory.
- **Missing zidren.toml.** Run commands in the directory containing the project file. Check [configuration](/docs/configuration.md).
- **Database connection failed.** Check the driver, database name, host and certificate. Run `zidren db check`. A new local SQLite file needs an initial migration.

## Browser tests with Playwright

Install Playwright and its Chromium browser in the Python environment that will run your tests. Set `PYTHON` to the interpreter path if needed.

```sh
python -m pip install playwright
python -m playwright install chromium
```

For the [multilingual books page](/docs/routing.md#translations-and-multilingual-routes), save this test as `tests/browser/books.py`.

```python
page.goto("/en/books")
expect(page.locator("h1")).to_have_text("Books")
page.locator('a[href="/ro/books"]').click()
expect(page.locator("html")).to_have_attribute("lang", "ro")
expect(page.locator("h1")).to_have_text("Cărți")
```

Run the suite from the project root.

```sh
zidren test --browser
zidren test --browser books
zidren test --browser --list
zidren test --browser --watch
```

Each Python file directly under `tests/browser` runs in headless Chromium against an isolated test server. Zidren supplies `page`, `base_url` and `expect`. Failed assertions and uncaught page errors fail the test. Prefix helper filenames with an underscore to exclude them from discovery. Run trusted scripts only, since they can access the network.

## Verify before release

Run `zidren check` to validate routes, components, styles and native handlers. Exercise dynamic URLs, invalid forms, a signed-out request and two separate users. Run the [standalone build](/docs/deployment.md) against test storage to catch deployment differences.

# Pages and syntax

## A dynamic page

Create `app/routes/people/[name]/page.zidren` and visit `/people/Ada`.

```zidren
<script>
  let name = params.name
  let languages = ["Rust", "Zidren"]
</script>

<main>
  <h1>Hello, {name}</h1>
  {#if name == "Ada"}
    <ul>
      {#each languages as language}
        <li>{language}</li>
      {/each}
    </ul>
  {:else}
    <a href="/people/Ada">Meet Ada</a>
  {/if}
</main>

<style>
  h1 { color: #b63808 }
</style>
```

## Markdown pages

Write `app/routes/about/page.md` in place of `page.zidren`. Parent layouts, components, static exports and live reload work with Markdown routes. Use trusted project sources because raw HTML and component tags enter the template compiler.

```md
# About this project

Read the **guide** or inspect the example.

<Card title="Getting started" />

[Back home](/)
```

Fenced code, inline code, tables and strikethrough are supported. Keep component tags on separate lines with blank lines around them.

## Rendering modes

Set `render = "hybrid"` in `zidren.toml` to choose the project default. Override it for a route with one top-level tag in `page.zidren`. Put it after the optional leading script block.

```zidren
<zidren:options render="client" />
```

| Mode | Initial document | Browser behavior |
| --- | --- | --- |
| `hybrid` (default) | Full HTML from Rust | Zidren attaches bindings and handlers to the existing DOM. Static production pages with native navigation need no runtime. |
| `client` | Metadata, styles and a compiled view | The browser evaluates interpolations, builds the page and activates bindings. The body requires JavaScript. |
| `server` | Full HTML from Rust | Native links and forms. Local interactivity requires [opt-in islands](/docs/components.md#islands-and-deferred-javascript). |

The choice covers the page and its layouts. Explicit external scripts still run on server pages. Rendering and navigation are separate settings. Client navigation between hybrid and client pages preserves the document. Entering a server page loads a new document.

In all modes Rust handles route matching, loaders, access checks, initial data and template structure such as loops. Client rendering still needs the Zidren server. Only use public values in browser expressions.

To embed selected public pages in a standalone server, see [Prerendering and regeneration](/docs/deployment.md#prerendering-and-regeneration).

## Page metadata

Place one optional `<zidren:head />` in a page or custom error page. Each field is optional. Expressions read the values available at that point in the template.

```zidren
<zidren:head
  title="Installation · Zidren"
  description="Set up the CLI and create your first app."
  markdown="/docs/installation.md"
/>
```

The server escapes these values and writes the title, description and alternate Markdown link into the initial head in every mode. A missing or blank title uses the project name. Use a root-relative Markdown path and provide the file under `public/` or serve it yourself. Navigation and enhanced form responses update the head and remove fields absent from the next page. Local state changes do not recompute metadata.

See [native SEO](/docs/seo.md) to set `image`, `type` and `canonical` on the same tag and generate social previews.

## Expressions and bindings

| Syntax | Use |
| --- | --- |
| `let count = 3` | Immutable local binding |
| `let mut count = 3` | State that a browser event can update |
| `let total = derived(count * 8)` | Recompute when a dependency changes |
| `prop title` | Required input to a component |
| `params.slug` | Decoded route segment |
| `query.q` and `query_all.tag` | First value or all values of a query key |
| `data.tasks` | Field returned by a Rust loader |
| `form.error` and `form.success` | Feedback from a page action |
| `actions.save` | Name submitted by an action form |

Use `+`, `-`, `*`, `/` and `%` for integer arithmetic. Compare values with `==`, `!=`, `<`, `>`, `<=` and `>=`. Use `!`, `&&` and `||` for boolean logic. Call server functions in Rust handlers. See [client state](/docs/state.md) for named events and [keyed lists](/docs/state.md#keyed-lists).

## Template rules

- An optional leading `<script>` accepts one `let name = expression` or `prop name` per line. A trailing semicolon is optional. Line comments start with `//`.
- Expressions support double-quoted strings, signed integers, booleans, arrays, local names, `params.name`, parentheses, arithmetic, comparisons, boolean operators and string concatenation. A condition requires a boolean. Iterate arrays with `{#each items as item}`.
- Interpolation escapes text and attributes. Use `href="/people/{name}"` for interpolation and `hidden={false}` for boolean attributes. Encode URL components separately when composing links. Use trusted templates and styles.
- Close tags explicitly except HTML void elements. Use `&lt;` to show a literal opening angle bracket in text.
- An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.
- The server evaluates the initial state. By default, only templates with interactive state, handlers or action forms need generated browser code.

# Native SEO

Zidren can generate a canonical link, Open Graph tags and a Twitter Card for each page. The metadata is present in the initial HTML, including in client rendering mode. The same settings work for the Rust server and [static exports](/docs/deployment.md#static-site-generation).

## Set the public URL

Add this section to the end of `zidren.toml`. Use the public address where readers will find the site, including the project path if you deploy under a subdirectory.

```toml
[seo]
site_url = "https://example.org/blog"
image = "/share.png"
sitemap = true
robots = true
```

Only `site_url` is required in this section. Use an absolute HTTP or HTTPS URL without a query string or fragment. Put the default preview image in `public/share.png`, or omit `image` if you have no default.

For a custom domain such as `https://zidren.org/`, set `site_url = "https://zidren.org/"`. A local image path such as `/share.png` then resolves to `https://zidren.org/share.png`.

## Customize a page

Create `app/routes/guides/static/page.zidren` and place its preview image in `public/static-guide.png`. If the page already has a [metadata block](/docs/pages.md#page-metadata), add the fields to that block.

```zidren
<zidren:head
  title="Building a static site"
  description="Publish a Rust site with Zidren."
  image="/static-guide.png"
  type="article"
/>

<main><h1>Building a static site</h1></main>
```

With the example configuration, a visit to `/guides/static?ref=newsletter` produces these values in the document head.

| HTML field | Value |
| --- | --- |
| Canonical link and `og:url` | `https://example.org/blog/guides/static/` |
| `og:title` and `twitter:title` | Building a static site |
| `og:description` and `twitter:description` | Publish a Rust site with Zidren. |
| `og:image` and `twitter:image` | `https://example.org/blog/static-guide.png` |
| `og:type` | `article` |
| `twitter:card` | `summary_large_image` |

The default Open Graph type is `website`. Zidren chooses `summary_large_image` when an image is available and `summary` otherwise. Set `twitter_card` in `[seo]` to either value to override this choice across the site.

## Canonical URLs

Automatic canonical URLs use the concrete route parameters, omit the query string and end with a slash. If two routes show the same article, set the preferred URL on the alias page.

```zidren
<zidren:head title="Building a static site" canonical="/guides/static/" />
```

Both `canonical` and `image` accept a path starting with one slash or an absolute HTTP or HTTPS URL. Use an absolute URL when the original article or image lives on another domain.

## Sitemap and robots.txt

The `sitemap` and `robots` switches are independent and both default to `false`. A generated `sitemap.xml` includes page routes, installed locales and concrete dynamic URLs listed in [static.paths](/docs/deployment.md#dynamic-paths). Static exports also include dynamic URLs discovered from rendered links. [Vercel request-time rendering](/docs/serverless/vercel.md#dynamic-pages) can serve more URLs than the sitemap lists. Requests do not change the sitemap.

```toml
static.paths = ["/posts/hello", "/posts/second"]

[seo]
site_url = "https://example.org/blog"
sitemap = true
robots = true
exclude = ["/account", "/old-guide", "/drafts/[slug]"]
```

Keep `static.paths` above the first TOML section. Use `exclude` to omit exact paths or route templates from the sitemap. Add aliases explicitly. Exclusion alone leaves pages accessible.

The generated `robots.txt` allows crawling and links to the sitemap when one exists. Files supplied in `public/robots.txt` or `public/sitemap.xml` take precedence individually. For a subdirectory deployment, crawler rules belong at the domain root. A file under `/blog/robots.txt` cannot set rules for the host.

## Verify the output

Run `zidren dev` and inspect the page source for `rel="canonical"`, `og:image` and `twitter:card`. Open `/sitemap.xml` and `/robots.txt` on the development server. The URLs inside should use your configured public address.

For a static build, run `zidren build --static` and inspect `dist/static/guides/static/index.html`, `dist/static/sitemap.xml` and `dist/static/robots.txt`. Check that each preview image exists at the URL shown in the HTML.

# Routing and layouts

Zidren maps files under `app/routes` to URLs. Put shared navigation in a layout and page content in the matching folder.

## Route files

| File under app/routes | Behavior |
| --- | --- |
| `page.zidren` | Home page |
| `about/page.md` | [Markdown page](/docs/pages.md#markdown-pages) at `/about` |
| `people/loading.zidren` | [Loading state](/docs/navigation.md#loading-states) for client navigation under `/people` |
| `people/404.zidren` | Missing paths under `/people` |
| `people/error.zidren` | Production render failures under `/people` |
| `people/new/page.zidren` | Static path with precedence over a parameter |
| `people/[name]/page.zidren` | Dynamic path with a decoded string in `params.name` |
| `people/[name]/server.rs` | Rust loader and optional form action for the adjacent page |
| `api/people/[id]/api.rs` | Standalone JSON endpoint with a decoded ID |
| `layout.zidren` | Outer layout. Place `<slot />` where child content belongs |
| `people/layout.zidren` | Wraps pages under people inside the outer layout |
| `404.zidren` | Unmatched requests |
| `500.zidren` | Rendering failures in production |

Public files take precedence over dynamic routes. Duplicate patterns and static URL collisions fail compilation. Pages support GET and HEAD. Routes with an action handler also support form POSTs. The root layout also wraps error pages.

Run `zidren check` to validate templates, references and route patterns. Value-dependent failures such as division by zero occur when the route renders. In development the browser shows the diagnostic. In production the error is logged and a generic or custom error page is returned.

See [JSON API routes](/docs/api.md) to serve JSON from a route without a page. An API and a page cannot occupy the same pattern. Use [query parameters](/docs/navigation.md#url-filters) for optional filters.

## Dynamic routes on serverless

For `people/[name]/page.zidren`, the [Vercel Rust adapter](/docs/serverless/vercel.md#dynamic-pages) passes the decoded segment to `params.name`. A new name can be served without a redeploy. A matching static file takes priority in prebuilt output. Static hosting needs concrete page URLs at build time.

The generated serverless adapters accept [Rust JSON endpoints](/docs/serverless.md#rust-api) under `app/routes/api/`. Choose a [native server](/docs/deployment/native.md) for adjacent `server.rs` loaders, middleware or protected pages.

## Route groups

Wrap a directory name in parentheses to share a layout without adding a URL segment. For example, these files put the catalog and checkout inside a shop layout while keeping the help page outside it.

```text
app/routes/layout.zidren
app/routes/(shop)/layout.zidren
app/routes/(shop)/items/[id]/page.zidren
app/routes/(shop)/checkout/page.zidren
app/routes/help/page.zidren
```

A request for `/items/42` renders the root layout, then the shop layout, then the item page with `params.id` set to `"42"`. The checkout URL is `/checkout`. Only the root layout wraps `/help`.

Groups can nest. Keep `server.rs` beside its page. The same URL rules apply to `api.rs`. Two groups that both define `/checkout` cause a route conflict. Quote names containing parentheses in the shell.

```sh
zidren make page "(shop)/items/[id]"
zidren check
```

## Translations and multilingual routes

Use a `[locale]` directory to serve the same page in multiple languages. Create two flat TOML dictionaries with matching keys.

**app/locales/en.toml**

```toml
"shop.title" = "Books"
```

**app/locales/ro.toml**

```toml
"shop.title" = "Cărți"
```

**app/routes/[locale]/books/page.zidren**

```html
<h1>{t("shop.title")}</h1>
<nav>
  <a href="/en/books" lang="en">English</a>
  <a href="/ro/books" lang="ro">Română</a>
</nav>
```

Visit `/en/books` and `/ro/books`. The heading and the document's `lang` attribute follow the selected language, including during [client navigation](/docs/navigation.md). Layouts and components use the same dictionary. Read `params.locale` to get the current route parameter.

Once you add a dictionary, `[locale]` accepts only installed locale names. Matching is case-sensitive, so `pt-BR.toml` matches `pt-BR`. With just the two dictionaries above, `/de/books` returns 404. Routes without a locale parameter use `en` if available, then the alphabetically first locale.

Pass a string literal to `t`. Missing keys display the key itself. Values are escaped as text. Quote dotted keys in TOML to keep the dictionary flat.

## Custom error pages

Create `app/routes/404.zidren` for unknown paths and `app/routes/500.zidren` for production rendering errors. Both use the root layout. Keep these templates independent of route-specific loader fields.

```zidren
<zidren:head title="Page missing" />
<main>
  <h1>Page missing</h1>
  <a href="/">Return home</a>
</main>
```

On the server, `app/routes/docs/404.zidren` handles unknown paths below `/docs`. Use `error.zidren` or `500.zidren` for render failures in production. Keep fallback pages independent of loader data. Development shows diagnostics. A static host uses its own error handling and the root `404.html`.

## Typed routes and link checks

Set `strict_links = true` to check literal root-relative `href` values against routes and assets during project compilation. Runtime expressions still need runtime checks. The language server suggests page paths inside `href` and strategies inside `prefetch`. Rebuild or update the Zidren language server in VS Code to use the new completions.

With strict links enabled the application build also generates Rust helper functions in `crate::urls`. For `app/routes/items/[id]/page.zidren`, call `crate::urls::to_items_by_id("tea pot")` for `Some("/items/tea%20pot")`. Invalid or empty segments return `None`. Each parameter takes one `&str`. The root helper is `to_home()`. Routes that normalize to the same helper name must be renamed.

```rust
let url = crate::urls::to_items_by_id("tea pot");
assert_eq!(url.as_deref(), Some("/items/tea%20pot"));
```

Run `zidren check` after moving a route to find broken literal links.

## Shared layout

Create `app/routes/people/layout.zidren`. Both static and dynamic people pages will render inside this layout.

```zidren
<nav><a href="/">Home</a></nav>
<main><slot /></main>
```

## External layout scripts

Place trusted JavaScript in `public/site.js` and reference it at the top level of `layout.zidren`.

```zidren
<slot />
<script src="/site.js" type="module" defer></script>
```

Use a static root-relative `src`, optional `type` and optional boolean `defer`. Keep the closing tag and leave the body empty. The compiler recognizes external script tags and attributes regardless of ASCII case. A leading plain `<script>` remains the Zidren language block.

Zidren collects scripts at the end of the document. The innermost layout takes precedence for duplicate URLs. Client-rendered pages load scripts after mounting. A client navigation loads any newly required URL once and keeps existing scripts active across visits. Use delegated event listeners on `document` for elements that may be replaced. For setup that needs the new DOM, call your initializer once when the script loads and register it with `document.addEventListener("zidren:navigate", init)`. Zidren fires this event after each successful in-place page change, including Back and Forward. Reload the document after editing a script.

# Components

## Define a component

Save this component as `app/components/Notice.zidren`.

```zidren
<script>
  prop title
</script>

<aside>
  <strong>{title}</strong>
  <slot />
</aside>

<style>
  aside { padding: 1rem; border-left: 4px solid #ff5714 }
</style>
```

## Pass props and children

Use it from any page or component. Component names come from PascalCase filenames and must be unique. Pass each required prop exactly once. Defaults make a prop optional. A slot receives the rendered child content in the caller's scope.

```zidren
<Notice title="Project created">Open your first page.</Notice>
```

## Named slots and fallback content

A component can place its caller's content in several locations. Save this example as `app/components/TaskPanel.zidren`.

```zidren
<section>
  <header>
    <h2><slot name="title">Tasks</slot></h2>
    <slot name="status" />
  </header>
  <slot>No tasks yet.</slot>
  <footer><slot name="actions" /></footer>
</section>
```

In the page, use `slot="status"` on a direct child to place it in the header. Group several children with `<zidren:fragment>` to place them together without adding an HTML wrapper.

```zidren
<script>
  let mut done = false
</script>

<TaskPanel>
  <span slot="status">{#if done}Done{:else}Open{/if}</span>
  <p>Prepare the launch notes</p>
  <zidren:fragment slot="actions">
    <button disabled={done} onclick={() => done = true}>Complete</button>
    <button disabled={!done} onclick={() => done = false}>Reopen</button>
  </zidren:fragment>
</TaskPanel>
```

The heading uses the fallback **Tasks**. The paragraph fills the unnamed slot. With `<TaskPanel />`, the body displays **No tasks yet.** The status and actions slots render nothing.

- Content supplied by the page keeps the page's variables, handlers and scoped styles. Fallback content runs in the component's scope only when that slot is missing.
- Put `slot="..."` on a direct child element or component. Put conditionals and loops inside a fragment. An explicitly empty fragment suppresses the fallback. Indentation between named children leaves the unnamed slot empty.
- Use a static name starting with a letter, followed by letters, digits, underscores or hyphens. Omit the name for the default slot. Each call can fill a given named slot once. `zidren check` reports unknown and duplicate names.
- If a child component declares a prop called `slot`, that prop takes precedence. Wrap the child in a named fragment to place it in a slot.

Try **Notifications** in the [Playground](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/ui/page.zidren) at `/ui`. Run `zidren ui add Panel` for the styled [Panel component](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Panel.zidren). The language server lists named slots on hover. In VS Code, use `zslot` and `zfragment` to insert the two sides of a named slot.

## Prop defaults and shorthand

Give a prop a default expression to make it optional. Save this example as `app/components/Field.zidren`, or run `zidren ui add Field` to get a styled version.

```zidren
<script>
  prop name
  prop label
  prop placeholder = label
</script>

<label>{label}<input {name} {placeholder} /></label>
```

In the calling page, `{label}` is shorthand for `label={label}`. The same syntax works for ordinary HTML attributes. Use the full form when the names differ or the value is an expression.

```zidren
<script>
  let mut label = "Workspace"
</script>

<label>Field label <input bind:value={label} /></label>
<Field name="team" {label} />
<Field name="project" label="Project" placeholder="Launch site" />
```

Changing the label updates the first placeholder in hybrid and client modes. The second keeps its explicit value. In server mode both fields render with their initial values.

Zidren evaluates a default only when the caller omits that prop. A default can read earlier props and bindings in the component. Explicit values such as `false`, `0` and `""` override the default. A bare boolean prop like `<Switch name="weekly" label="Weekly summary" checked />` passes `true`. Props are read-only by default.

Try the [Playground demo](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/ui/page.zidren) at `/ui`. In VS Code, type `zprop` to insert a prop with a default.

## Two-way component bindings

Declare `prop mut` for a value the component can change. For example, save this as `app/components/NameField.zidren`.

```zidren
<script>
  prop mut value = ""
</script>

<label>Team name <input bind:value /></label>
```

In the page, use `bind:value={team}` to share one variable. Typing updates the greeting. Clicking Clear resets the input immediately.

```zidren
<script>
  let mut team = "Studio"
</script>

<NameField bind:value={team} />
<p>Hello, {team}!</p>
<button disabled={team.is_empty()} onclick={() => team = ""}>Clear</button>
```

| How you call the component | Where edits go |
| --- | --- |
| `<NameField bind:value={team} />` | Both the caller and the component read and write `team`. |
| `<NameField bind:value />` | Shorthand for `bind:value={value}` when the caller has a mutable variable named `value`. |
| `<NameField value={team} />` | Each instance starts with a copy of `team` and keeps its edits locally. Later changes to `team` leave the draft alone. |
| `<NameField />` | The instance starts with its own default. A declaration without a default requires a value or binding. |

Bind to a single `let mut` or `prop mut` name. A wrapper component can forward the binding through multiple levels. Regular `prop` values still follow changes from the caller in one direction. Use only one spelling per prop on a component.

The same shorthand works on form controls, including `<input type="checkbox" bind:checked />`. Server rendering supplies initial values. Live updates require hybrid or client rendering. Binding a value does not save it to a database.

Run `zidren ui add Field Switch` for [Field](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Field.zidren) and [Switch](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Switch.zidren) with two-way bindings. The command preserves existing files. If you already copied the components, update their declarations and inputs using the linked examples. VS Code offers `zbind` for a mutable prop.

## Error boundaries

Wrap a component in `{#boundary}` when the surrounding page should remain usable if that component fails. For example, a product page can still show the price and checkout button if the recommendations fail to render.

```html
{#boundary}
  <Recommendations items={data.items} />
{:catch}
  <p>Recommendations are unavailable.</p>
{/boundary}
```

Zidren discards partial markup and bindings from a failed render. If the fallback also fails, the error reaches the enclosing boundary or the [page error handler](/docs/routing.md#custom-error-pages).

On interactive pages, a failing reactive binding or template event handler can also trigger the fallback. The browser receives a static snapshot of the fallback even when the first render succeeds. Keep it independent of the failing data and safe to send to every visitor. Reload or navigate to retry. Route loader errors, global effects and arbitrary JavaScript errors are outside the boundary.

## Responsive images

Put a still image in `app/images/Cover.jpg`. Zidren creates a component named `Cover`. Choose a unique PascalCase filename so it does not collide with another image or component.

```html
<Cover alt="Books on a library shelf" sizes="(max-width: 700px) 100vw, 50vw" />
```

The generated `picture` offers AVIF and WebP variants through `srcset`. The browser uses `sizes` to select a file. Here the image occupies the full viewport width on small screens and half on larger screens. The default is `100vw`. Set the displayed width with CSS. Supply `alt=""` for decorative images.

Zidren applies orientation, preserves aspect ratio and includes intrinsic dimensions. A 900-pixel-wide source produces 320, 640 and 900 pixel variants in each format. Larger images can also use 960, 1280 and 1600 pixel widths. The largest variant is capped at 1920 pixels. Small images are never enlarged.

Use PNG, JPEG or WebP up to 12 megapixels and 8192 pixels per side. All files in `app/images` are processed when the project loads. Keep animations and unchanged files in `public`. For user uploads, see [Resize images](/docs/storage.md#resize-images).

## Islands and deferred JavaScript

In `zidren.toml`, choose server rendering and register each interactive component by name.

```toml
render = "server"

[islands]
Counter = "visible"
```

Create `app/components/Counter.zidren`.

```zidren
<script>
  let mut count = 0
</script>
<button onclick={() => count += 1}>Count {count}</button>
```

Use `<Counter />` in your server page. The HTML arrives with the page. A small module loads the interactive runtime on demand. Each instance has its own state. Choose `visible`, `idle` or `load` for activation. Use independent components without parent bindings, enhanced actions or layout scripts. Hybrid and client pages continue to mount their own component trees. Serve modules over HTTP for local testing.

## UI library

```sh
zidren ui list
zidren ui add Panel Button Switch
```

The CLI copies editable components into your project. See the [UI kit](/docs/ui.md) for all six components, their required props and theme variables.

# UI kit

The CLI copies six editable components into `app/components`. Each file contains its own styles. You can change markup, props and interactions in your project.

## Install components

```sh
zidren ui list
zidren ui add Panel Button Field Switch Alert Disclosure
```

Ask for just the files you need. If the selection includes an unknown name or an existing component, resolve the conflict before retrying.

## Props and slots

| Component | Required props | Content |
| --- | --- | --- |
| Panel | None | Optional `title` defaults to Overview. Slots for title, status, body and actions |
| Button | `href` | Link text with an arrow |
| Field | `name`, `label` | Optional placeholder defaults to the label. Use `bind:value` to share edits |
| Switch | `label`, `name` | Native switch with an optional `bind:checked` binding |
| Alert | `title` | Message with a dismiss button |
| Disclosure | `title` | Text inside native details |

```zidren
<Panel title="Workspace">
  <Field name="team" label="Team name" placeholder="Studio" />
  <Switch label="Weekly summary" name="digest" />
  <Disclosure title="Who receives it?">Workspace owners.</Disclosure>
  <Button href="/settings">Open settings</Button>
</Panel>
<Alert title="Welcome">Choose a name to get started.</Alert>
```

Create the destination with `zidren make page settings`. For [form actions](/docs/handlers.md), use a native submit button. The kit's Button renders a link. An unchecked Switch omits its field when the form submits.

See [named slots](/docs/components.md#named-slots-and-fallback-content) and [component bindings](/docs/components.md#two-way-component-bindings) to customize these controls.

## Customize the theme

Set CSS variables on a parent in your layout. Each component reads the variables it uses and supplies a fallback.

```zidren
<div class="workspace"><slot /></div>

<style>
  .workspace {
    --z-panel: #18181b;
    --z-text: #f7f7f8;
    --z-border: #343438;
    --z-accent: #ff6729;
    --z-on-accent: #120c08;
  }
</style>
```

# Styling

## Scoped CSS

```zidren
<p class="note">New project</p>

<style>
  .note { color: #ff5714 }
  @media (max-width: 600px) {
    .note { font-size: 14px }
  }
</style>
```

An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.

## Inline global CSS

Put shared rules or compiled Tailwind CSS in `app/global.css`. Zidren inserts this CSS before the route's scoped rules in a single `<style>` block in the document head. Remove any stylesheet link for the same file. Each page carries the CSS, so the browser can render it without a separate stylesheet request.

Use root-relative URLs such as `url(/inter.woff2)` for assets in `public/`. Relative URLs in inline styles resolve against the page URL. Run your own CSS generator first if you use Tailwind directives. Zidren expects finished CSS and minifies it for production.

## Conditional classes

Use `class:name={condition}` on an HTML element to add a CSS class when a boolean expression is true. When the binding and the class have the same name, `class:active` is shorthand for `class:active={active}`.

```zidren
<script>
  let mut active = false
</script>

<button class="filter" class:active class:is-idle={!active}
        aria-pressed={active} onclick={() => active = !active}>
  Favorites
</button>

<style>
  .filter { padding: .6rem 1rem; border: 0; border-radius: .5rem }
  .active { background: #5535be; color: white }
  .is-idle { background: #f1eefe; color: #5535be }
</style>
```

Zidren keeps the base `class` value first and appends enabled classes in source order. Each name appears once. A false directive leaves a matching base class intact. Use an explicit condition for hyphenated names like `is-idle`. Pass a boolean prop to apply a directive inside a component.

Server rendering evaluates classes on each request. In hybrid and client modes, changing the binding also updates the element in place. Use the same binding for `aria-pressed` to expose the button state to assistive technology.

## Styles across routes

Zidren collects the CSS of the current route, its layouts and every component they reference, including nested components, slots and conditional branches. Each template contributes its rules once. This works the same way in development and production. A form action can reveal another branch without downloading more CSS.

A `:global(...)` selector can affect the whole document while its template is in use. Put application-wide rules in `app/routes/layout.zidren`. The custom `404.zidren` and `500.zidren` pages use their own CSS and the root layout.

## External stylesheets

Put compiled CSS in `public/site.css` and reference it in the root layout. When using Tailwind, include the project's .zidren templates in your CSS build.

```zidren
<link rel="stylesheet" href="/site.css" />
<slot />
```

# Client state

## Mutable and derived values

```zidren
<script>
  let mut count = 0
  let doubled = derived(count * 2)
  let mut label = "Total"
  fn increment() {
    count += 1
  }
</script>

<input aria-label="Label" bind:value={label} />
<button onclick={increment}>Add</button>
<button disabled={count == 0} onclick={() => count = 0}>Reset</button>
<p>{label}: {doubled}</p>
```

Each component instance owns its mutable state. A change updates expressions that read the changed binding, including through derived values. Assignments in the same handler run in order and the browser applies their UI changes together. For a condition like `enabled && ready`, changing `ready` has no effect while `enabled` is false.

## Events and bindings

A handler can assign values to mutable names, including compound assignments. Named functions take no arguments. Supported event attributes are `onclick`, `ondblclick`, `oninput`, `onchange`, `onfocus`, `onblur`, `onreset`, `onsubmit`, `ontoggle`, `onkeydown` and `onkeyup`. The binding updates before the control's `oninput` or `ontoggle` handler reads it. This is a restricted expression language. It does not execute arbitrary JavaScript or Rust.

Bind `value` to a string or integer and `checked` to a boolean. Keep reactive arithmetic within the safe integer range of JavaScript. Use [mutable lists](/docs/state.md#mutable-lists) to add, remove and reorder rows. For client-side filtering, bind `hidden` on each row to a reactive expression. Both branches of reactive conditions are present in the browser. Always decide what a user may access in the server handler.

See [the calculator](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Plan.zidren) and [Rust handlers](/docs/handlers.md) for examples.

For state shared between components or pages, see [Stores and context](/docs/stores.md). To read API data, see [Requests and server functions](/docs/requests.md).

## Conditional branches

Use `{:else if}` to check another condition in the same block. The first true condition wins. Finish with one optional `{:else}` for the remaining cases and close the block with `{/if}`.

```zidren
<script>
  let mut seats = 1
</script>

<label>Seats <input type="number" min="1" bind:value={seats} /></label>
{#if seats < 1}
  <p>Choose at least one seat.</p>
{:else if seats == 1}
  <p>Individual plan</p>
{:else if seats <= 10}
  <p>Team plan</p>
{:else}
  <p>Business plan</p>
{/if}
```

In hybrid and client modes, changing the seat count updates the visible branch without a request. Reactive branches can all be present in the browser. Check permissions on the server before sending private data. In server mode, Zidren renders the selected branch on each request.

## Live text search

Bind a search field to local state and hide rows that do not match. This example starts with the URL value from `?q=rust`. Typing filters the loaded list without a request or a page reload.

```zidren
<script>
  let languages = ["Rust", "TypeScript", "Python"]
  let mut search = query.q
  let term = derived(search.trim().to_lowercase())
</script>

<label>Search languages <input type="search" bind:value={search} /></label>
<button disabled={search.is_empty()} onclick={() => search = ""}>Clear</button>
<ul>
  {#each languages as language}
    <li hidden={!language.to_lowercase().contains(term)}>{language}</li>
  {/each}
</ul>
```

Text methods work in server, hybrid and client templates. Live updates require hybrid or client rendering. Matching is literal and case-sensitive. Lowercase both sides to ignore case. An empty search matches every row.

| Expression | Result |
| --- | --- |
| `text.trim()` | Text without leading or trailing Unicode whitespace |
| `text.to_lowercase()`, `text.to_uppercase()` | Text converted to lowercase or uppercase |
| `text.is_empty()` | True for an empty string. Use `text.trim().is_empty()` to include whitespace-only input |
| `text.contains(term)` | True if the text contains the substring |
| `text.starts_with(term)`, `text.ends_with(term)` | True for a matching prefix or suffix |

These methods accept strings. The compiler checks method names and argument counts. A hidden row remains in the browser, so filter private records on the server before rendering the list.

## List and text methods

| Expression | Result |
| --- | --- |
| `items.len()` | Number of items |
| `items.is_empty()` | True for an empty list |
| `items.contains(value)` | Exact membership for strings, integers or booleans. The number `2` and the string `"2"` are distinct. |
| `items.join(", ")` | Combine scalar items with a text separator |
| `text.split(",")` | Split on a literal separator and keep empty fields |
| `text.len()`, `text.split("")` | Count Unicode scalar values or return them as a list |

These methods work in initial renders and reactive expressions. For example, `"one,two".split(",").join(" + ")` returns `"one + two"`. A single emoji can contain several Unicode scalar values.

## Keyboard shortcuts and event modifiers

Use a key after `:` to match a specific key. Append modifiers with `|`. This example previews text locally when you submit the form or press Ctrl+Enter. Escape clears the editor.

```zidren
<script>
  let mut draft = ""
  let mut preview = ""
  fn apply() { preview = draft.trim() }
</script>
<form onsubmit|preventDefault={apply}>
  <textarea aria-label="Draft" bind:value={draft}
    onkeydown:Enter|ctrl|exact|preventDefault={apply}
    onkeyup:Escape={() => draft = ""}></textarea>
  <button>Preview</button>
</form>
<output>{preview}</output>
```

| Modifier | Effect |
| --- | --- |
| `preventDefault` | Cancel a matching browser action, such as a newline or form submission. |
| `stopPropagation` | Keep a matching event from bubbling to ancestors. |
| `self` | Handle events originating on this element only. |
| `once` | Remove the handler after its first match. |
| `ctrl`, `alt`, `shift`, `meta` | Require the specified keyboard modifiers. Use `meta` for Command on macOS. |
| `exact` | Reject extra keyboard modifiers. Use it alone to require none. |
| `noRepeat` | Ignore repeated key presses while the key is held down. |

Key filters accept a single ASCII letter (case insensitive), a digit, or `Enter`, `Escape`, `Tab`, `Space`, `Backspace`, `Delete`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `ArrowUp`, `ArrowDown`, `ArrowLeft` or `ArrowRight`. Filtered keyboard handlers ignore events during text composition. Unmatched events keep their native behavior.

These handlers run in hybrid and client modes. Keep a working native form action for submissions that need to reach a server without scripting. Using `onsubmit|preventDefault` also cancels Zidren's enhanced submission.

## Radio buttons and checkbox groups

Use `bind:group` on radio inputs to select one value. On checkboxes it manages a list. A selection made in a child component can update a parent's list through a [mutable prop](/docs/components.md#two-way-component-bindings).

```zidren
<script>
  let mut days = 7
  let mut topics = ["News"]
</script>

<label><input type="radio" name="days" value={1} bind:group={days} /> Daily</label>
<label><input type="radio" name="days" value={7} bind:group={days} /> Weekly</label>
{#each ["News", "Tips", "Events"] as topic}
  <label><input type="checkbox" name="topic" value={topic} bind:group={topics} /> {topic}</label>
{/each}
<p>Every {days} days · {topics.len()} selected · {topics.join(", ")}</p>
<button type="button" disabled={topics.is_empty()} onclick={() => topics = []}>Clear</button>
```

Give each option a distinct value and use the same HTML `name` within a group. Use a different name for each independent radio group in a form. Specify the input type literally. The value can be a string, integer or boolean expression. `bind:group` controls the checked state, so leave off `checked`, `bind:checked` and `bind:value`.

The checkbox list appends new selections in click order. Native forms submit checked controls in document order as strings. Read repeated GET values with `query_all.topic` or use [form.all](/docs/handlers.md#field-validation) in a POST action. Server rendering sets the initial checked attributes even without scripting. Use hybrid or client mode for live summaries and programmatic updates.

## Selects, text areas and reset

Try the [digest builder](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/preferences/page.zidren) at `/preferences` in the Playground. The preview runs locally and sends no email.

```zidren
<script>
  let mut note = "Team news"
  let mut audience = ["Team"]
  let mut open = false
</script>
<form onreset={() => open = false}>
  <label>Intro <textarea name="note" bind:value={note}></textarea></label>
  <details bind:open>
    <summary>Recipients</summary>
    <select aria-label="Audience" multiple name="audience" bind:value={audience}>
      <option value="Team">Team members</option>
      <option value="Leads">Team leads</option>
    </select>
  </details>
  <p>{note} · {audience.join(", ")}</p>
  <button type="reset">Restore defaults</button>
</form>
```

Use a string or integer for a single select and a list of strings for a multiple select. Declare `multiple` statically. User selections in a multiple select follow option order. Use explicit option values when the label differs from the submitted text. Leave the body of a bound textarea empty. Zidren renders the initial text and selected options in server HTML.

In hybrid and client modes a native reset restores the initial values of the form's bound controls, including groups. Cancelling the reset keeps the edits. Use `onreset` for other state such as the open panel above. A `<details>` element exposes its expanded state through `bind:open` and emits `ontoggle` when it changes.

Use `<input type="checkbox" bind:checked={approved} bind:indeterminate={mixed} />` with two mutable booleans for a mixed checkbox. The browser clears the mixed state on user input. Only the checked state affects submission. The mixed appearance needs the browser runtime.

## Mutable lists

In a reactive loop, use the item itself or a direct field such as `(member.id)` as the key. Each key must be a unique string or safe integer. The [release checklist](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/list/page.zidren) uses unique task names. Reversing the list moves the existing rows, including their checkbox state.

```zidren
<script>
  let mut tasks = ["Design", "Engineering"]
  let mut title = ""
  fn add() {
    tasks.push(title.trim())
    title = ""
  }
</script>
<input bind:value={title} />
<button disabled={title.trim().is_empty() || tasks.contains(title.trim())} onclick={add}>Add</button>
<button onclick={() => tasks.reverse()}>Reverse</button>
<button onclick={() => tasks.clear()}>Clear</button>
{#each tasks as task, i (task)}
  <label><input type="checkbox" />{task}</label>
  <button onclick={() => tasks.remove(i)}>Remove</button>
{:else}
  <p>No tasks yet.</p>
{/each}
```

Omit the key for positional updates. The index is zero-based. Use a new array assignment to replace the entire list.

Try the [Release checklist](http://127.0.0.1:3000/list) after starting `zidren dev` in `examples/playground`. Check a task, reverse the order and confirm that the same task remains checked.

## Row numbers and empty lists

Use the optional second binding in `{#each}` for the zero-based position of a row. Add `{:else}` to render a message once when the list is empty. Try this page with `?tag=Rust&tag=Zidren`, then remove the query string.

```zidren
{#each query_all.tag as tag, i}
  <p>{i + 1}. {tag}</p>
{:else}
  <p>No tags yet.</p>
{/each}
```

In a keyed list, use `{#each data.members as member, i (member.id)}`. The ID preserves row state when members move. The index follows the current order. Nested lists start counting at zero again. The empty branch can use outer bindings, including those from a parent loop. The current item and index exist only in the key and row body.

Zidren checks the source list on each render, including after a server action. Hiding every row with a local search leaves the list populated. Use a separate message for a search with no matches.

## Keyed lists

In Studio, the TaskEditor component owns a mutable draft. When a server action can insert, remove or reorder records, give each row a stable key. The [Studio example](/docs/sessions.md) uses the database ID so each task keeps its own draft title when completing a task moves it down the list.

```zidren
{#each data.tasks as task (task.id)}
  <article>
    <span>{task.title}</span>
    <TaskEditor id={task.id} title={task.title} form={form} />
  </article>
{/each}
```

Use an immutable string or integer unique within the current list. Keys can repeat in separate lists or under different keyed parents. Duplicate keys in one list cause a render error. Keys appear in the browser, so choose public values.

On in-place updates, Zidren matches the row's elements and child component state by key. Removing a row discards its state. Changing the key starts a fresh row. Navigation, session changes and full reloads reset local state. Plain `{#each items as item}` uses positional matching.

In Studio, open **Task options**, edit the title, close the panel and check the task. Reopen its options to see the draft. **Undo** restores the saved title and **Save** writes it to SQLite.

# Stores and context

Use `let mut` for state owned by a single component and [bind a prop](/docs/components.md#two-way-component-bindings) for direct parent and child edits. A store shares a value by name. Context makes a value available to a subtree.

## Share a value with a child

```zidren
<script>
  let mut seats = store("seats", 3)
  let mut currency = context("currency", "USD")
  let mut large = false
  fn classify() { large = seats > 5 }
  effect(classify)
</script>
<SeatPicker />
<p>{seats} seats · {#if large}Large team{:else}Small team{/if}</p>
```

Save the following child as `app/components/SeatPicker.zidren` and the parent above as `app/routes/page.zidren`.

```zidren
<script>
  let mut count = store("seats")
  let mut unit = context("currency")
</script>
<label>Seats ({unit}) <input type="number" bind:value={count} /></label>
```

Type 8 in the picker. The parent displays **8 seats · Large team** because `count` and `seats` point to the same store. The label reads **Seats (USD)** because the child inherits the currency.

## Choose a scope

| Declaration | Scope |
| --- | --- |
| `let mut seats = 3` | One component instance |
| `let mut seats = store("seats", 3)` | A named value shared across components and ordinary client navigation in this tab |
| `let mut currency = context("currency", "USD")` | The current component and its descendants. A nested provider can supply a different currency. |

Use `let mut` for both stores and context. The shared name must be a literal identifier such as `"seatCount"`. Declare a shared value with a default before reading it by name without a default. A missing provider causes a render error. Initialize a store on every independently accessible route for first loads and server rendering. The first initializer supplies the value when the store is new. Use consistent names and types. Full reloads, session resets and organization switches discard client state. Keep private data on the server.

## Reactive effects

Define a handler before passing it to `on_mount(handler)`, `effect(handler)` or `on_destroy(handler)`. Hooks run in the browser. Effects track the bindings they read. Avoid writing back into an effect's own dependencies. Hooks follow the mounted page program, so replacing that program during navigation, form updates or live editing runs cleanup and mounts again. Declare hooks and resources outside reactive lists.

## Lifecycle hooks

Put this example in `app/routes/counter/page.zidren`. In a hybrid or client page, the first mount changes the label to **Ready**. Click **Add** twice to change the label from **Small team** to **Large team**. Follow the link and return using client navigation. The store retains the number of seats and the cleanup handler records the last count.

```zidren
<script>
  let mut seats = store("counterSeats", 4)
  let mut previous = store("lastSeats", 0)
  let mut ready = false
  let mut large = false
  fn start() { ready = true }
  fn classify() { large = seats > 5 }
  fn leave() { previous = seats }
  on_mount(start)
  effect(classify)
  on_destroy(leave)
</script>
{#if ready}<p>Ready</p>{/if}
<p>{seats} seats · {#if large}Large team{:else}Small team{/if}</p>
<p>Last visit ended with {previous} seats.</p>
<button onclick={() => seats += 1}>Add</button>
<a href="/">Home</a>
```

## Try it in Launch

Run `zidren dev` in `examples/launch` and open [Launch](http://127.0.0.1:3015/). Set the seat count to 12, open **View seat summary** and use Back. Both routes use the store named `seats`. Reload the browser to start again at 3. See [Requests and server functions](/docs/requests.md) for the quote calculation.

# Navigation

Client navigation is enabled by default on hybrid and client pages. Use regular links in a component. Add `data-reload` when a link should load a new document.

```zidren
<a href="/projects/42">Open project</a>
<a href="/projects/42" data-reload>Open with a full page load</a>
```

## Page transitions

A direct visit uses the selected rendering mode. With JavaScript enabled, ordinary same-origin clicks request the next route from the server. It runs the loader with the current session and returns markup or a compiled view, metadata, bindings and the stylesheet reference. The frontend waits for new styles, replaces the body and starts the new route with fresh state. This also resets layout state and unsaved form fields. Keep persistent data on the server.

The browser restores scroll positions on Back and Forward. History visits request fresh content. Only the latest navigation can update the page, and pending form actions finish before the next loader runs. The document root has `aria-busy="true"` while waiting. The runtime moves focus to the fragment target or main content.

## Scroll position

New pages open at the top. A URL fragment scrolls to the matching ID. Give independent scroll containers such as a sidebar a unique, stable `data-scroll-key` across routes. Use `data-preserve-scroll` on a link to keep the document position while changing a filter.

```zidren
<nav data-scroll-key="guides">
  <a href="/docs/pages">Pages</a>
  <a href="/docs/state">State</a>
</nav>
<a href="?status=active" data-preserve-scroll>Active</a>
```

Keep shared stylesheets as matching top-level links in a common layout. Zidren leaves them attached while swapping page content.

## Link prefetching

Add this table to `zidren.toml`.

```toml
[navigation_options]
prefetch = "hover"
transition_ms = 140
```

```zidren
<a href="/docs" prefetch="viewport">Read the guide</a>
<a href="/news" prefetch="hover">News</a>
<a href="/settings" prefetch="none">Settings</a>
```

Prefetch defaults to `none`. Hover also responds to keyboard focus. Viewport uses IntersectionObserver. The helper skips cross-origin links, downloads and browsers reporting Data Saver. It bounds pending hints and reuses a public navigation response for up to ten seconds. History visits still load fresh data. Submissions and completed navigations clear the cache. Static exports and native navigation use browser document hints. Backend projects skip speculative requests. Enabling prefetch adds a small script even to server-rendered pages.

## View transitions

Set `navigation_options.transition_ms = 0` to disable the default transition. For finer control define `@view-transition` in your CSS and style the view-transition pseudo-elements. Respect reduced motion in custom animations.

## Loading states

Place static markup in `app/routes/loading.zidren` or a nested file such as `app/routes/docs/loading.zidren`. Client navigation shows the closest matching status panel after 150 ms. Style `[data-zidren-loading]` in `app/global.css`. For a minimal panel, save the following markup in the loading file.

```zidren
<p>Loading the next page...</p>
```

Full document loads use the browser's own loading behavior.

## Native links

Links with `data-reload`, `download`, `rel="external"`, a different target, or a filename extension use native navigation. Same-page anchors, modified clicks and external links retain normal browser behavior. If the server cannot supply a navigation response, the browser opens the URL normally. To use native navigation throughout the project, add this line to `zidren.toml` and rebuild for deployment.

```toml
navigation = false
```

This leaves reactive bindings and enhanced POST actions enabled. Remove the setting to restore client navigation.

## URL filters

Use a GET form when a search or filter should survive a reload and appear in a shared link. For example, open `/?q=team&tag=Sales&tag=Productivity` with this page.

```zidren
<form method="get" action="/">
  <input type="search" name="q" value={query.q} aria-label="Search" />
  {#each query_all.tag as tag}
    <input type="hidden" name="tag" value={tag} />
  {/each}
  <button>Search</button>
</form>
<p>Results for {query.q}</p>
```

`query.q` reads the first decoded value or an empty string. `query_all.tag` returns every value in request order or an empty list. A route parameter such as `params.slug` is independent of a query key named `slug`.

Submitting a GET form replaces the query string with the submitted fields. The hidden fields above preserve both tags. By default, same-origin GET forms targeting the current window update the URL and results in place. Add `data-reload` to the form or submit button to force native submission. Server pages and browsers with scripting disabled use native submission.

In a Rust loader or action, `ctx.query.get("q")` returns `Option<&str>` and `ctx.query.all("tag")` returns `&[String]`.

# Requests and server functions

Call a JSON API with `http("api").get()`. The path resolves to `/api` even on nested pages. For automatic loading and caching, use `resource()`. For a Rust function with checked arguments, use `server()`. All three work in hybrid and client pages.

For continuous updates, see [WebSockets and server-sent events](/docs/realtime.md). Zidren supports `websocket("/socket")` and `sse("/feed")` directly in a page script.

## HTTP client

For a single endpoint, put the URL in `http()` and the method after it.

```zidren
<script>
  let users = http("api").get()
</script>

{#await users}
  <p>Loading...</p>
{:then rows}
  {#each rows as user}
    <p>{user.name}</p>
  {:else}
    <p>No users yet.</p>
  {/each}
{:catch problem}
  <p role="alert">{problem.status} {problem.message}</p>
{/await}
```

This example expects `GET /api` to return a JSON array such as `[{"name":"Ada"}]`. In Launch, change the URL to `"api/people"` to try it against the directory endpoint.

## Try all five methods

Run `zidren dev` in `examples/launch` and open [the HTTP playground](http://127.0.0.1:3015/http). Try all five methods, then clear the title and click **PATCH** to see a validation error. The endpoint previews changes without saving them.

To run this example in your own project, put the client in `app/routes/page.zidren` and the server in `app/routes/api/preview/api.rs`. Restart `zidren dev` after adding the Rust handler.

**Client**

```zidren
<script>
  let api = http("api/preview").get()
  let mut title = "A new release"
</script>

<input bind:value={title} />
<button onclick={() => api.get()}>Read</button>
<button onclick={() => api.post({ title })}>Create</button>
<button onclick={() => api.put({ title })}>Replace</button>
<button onclick={() => api.patch({ title })}>Update</button>
<button onclick={() => api.delete()}>Delete</button>

{#await api}
  <p>Sending...</p>
{:then result}
  <p>{api.status} {result.title}</p>
{:catch error}
  <p role="alert">{error.status} {error.message}</p>
{/await}
```

**Server**

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Deserialize)]
pub struct Draft {
    title: String,
}

fn preview(method: &str, draft: Draft) -> Result<Data> {
    let title = draft.title.trim();
    if title.is_empty() || title.chars().count() > 80 {
        return Err(invalid("Enter a title with 1 to 80 characters."));
    }
    Ok(json!({ "method": method, "title": title }))
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "GET", "title": "Launch day" }))
}

pub fn post(_: &Context, draft: Draft) -> Result<Data> {
    preview("POST", draft)
}

pub fn put(_: &Context, draft: Draft) -> Result<Data> {
    preview("PUT", draft)
}

pub fn patch(_: &Context, draft: Draft) -> Result<Data> {
    preview("PATCH", draft)
}

pub fn delete(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "DELETE", "title": "Draft removed" }))
}
```

The declaration above sends one GET when the component mounts. The **Read** button repeats it. To wait for a click, declare `let api = http("api/preview")` without `.get()`. Only GET runs automatically. Put writes in event handlers.

Each call updates `api.loading`, `api.data`, `api.status` and `api.error`. A new request cancels a pending GET. A pending write ignores further calls on that client. Use separate clients for independent requests.

## Direct calls and base URLs

When you do not need to display the response, call a method directly in a handler.

```zidren
<script>
  let title = "Launch day"
  fn save() { http("api/preview").post({ title }) }
</script>

<button onclick={save}>Save</button>
<button onclick={() => http("/api/preview").delete()}>Delete</button>
```

For multiple endpoints, choose a base URL such as `let api = http("/api")` and call `api.get("/people")`. With `let api = http()` supply a local path starting with `/` or an absolute HTTPS URL to each method. Omit the URL argument when you already supplied the full endpoint to `http`.

| Method | Behavior |
| --- | --- |
| `api.get(url, options)` | Read JSON |
| `api.post(url, body, options)` | Send a new JSON object |
| `api.put(url, body, options)` | Replace a record |
| `api.patch(url, body, options)` | Update selected fields |
| `api.delete(url, options)` | Delete without a request body |

Omit `options` for the defaults. A missing body defaults to `{}`. Write `{ title }` to send a binding under its own name or `{ name: title.trim(), published: true }` to compute fields. A 204 or 205 response succeeds with empty data. Other successful responses must contain JSON.

## External APIs

Use a fixed HTTPS base URL for a service. Replace the example origin with your own API. With `let api = http()` you can also pass a full URL directly, as in `api.get("https://api.example.com/posts")`.

```zidren
<script>
  let posts = http("https://api.example.com/v1")
  let id = 42
  let mut term = ""
  fn search() {
    posts.get("/posts", {
      params: { q: term, limit: 10 },
      headers: { "Accept": "application/json" },
      timeout: 5000
    })
  }
  fn publish() {
    posts.patch("/posts/{id}", { published: true }, { timeout: 5000 })
  }
</script>

<input type="search" bind:value={term} />
<button onclick={search}>Search</button>
<button onclick={publish}>Publish</button>
<p aria-live="polite">{posts.status} {posts.error}</p>
```

For a single external GET you can also declare `let posts = http("https://api.example.com/v1/posts").get()`.

| Option | Example | Behavior |
| --- | --- | --- |
| `params` | `{ q: term, tag: ["rust", "web"] }` | Appends encoded query parameters, repeating the key for each list item |
| `headers` | `{ "Accept": "application/json" }` | Adds request headers. Zidren manages Content-Type and its own CSRF headers |
| `timeout` | `5000` | Stops waiting for the API response after five seconds |

Zidren encodes each URL placeholder and query parameter. The timeout is a positive number of milliseconds for the API fetch. A network failure, timeout or blocked cross-origin response has status zero. Timing out does not undo a write already received by a server.

Relative URLs use the application's session and automatic CSRF protection for writes. Absolute URLs use browser CORS, omit cookies and send no automatic Zidren credentials or referrer. Redirects fail. HTTP is accepted for loopback development only. The external service must allow your origin, methods and headers. See [MDN on cross-origin requests](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch#making_cross-origin_requests).

Template code and custom headers are visible to the browser. Keep private API keys in Rust. For services that require a secret or do not allow browser access, expose a dedicated local handler that calls a fixed upstream endpoint.

## Choose a request binding

| Task | Use |
| --- | --- |
| Render data in the initial response or without browser scripts | A [Rust loader](/docs/handlers.md#load-and-save-notes) and `data` |
| Load once when a component mounts | `http("api/people").get()` |
| Send JSON on a click | `http("api/preview").patch({ title })` in the handler |
| Repeat a GET when a search term changes and reuse cached results | `resource("/api/estimate", 60)` |
| Call Rust from a click handler and display its result | `server("/api/estimate")` and `.call(seats)` |
| Submit form fields, show errors or redirect | A [form action](/docs/handlers.md#field-validation) |
| Define PUT, PATCH or DELETE endpoints | [JSON API routes](/docs/api.md) |

Declare `resource()` and `server()` bindings with `let`. Use a local application path starting with a single slash. Keep the path fixed for `server()`. A `resource()` URL can include declared bindings in braces. These two bindings reject external URLs, fragments and paths under `/_zidren/`. Use `http()` for external APIs.

## Request a quote

Create the two files below in a Zidren project. The Client example goes in `app/routes/page.zidren`. The Server example goes in `app/routes/api/estimate/api.rs`. Both requests use the same path. GET reads the unit price and POST computes the total.

**Client**

```zidren
<script>
  let mut seats = 3
  let price = resource("/api/estimate", 60)
  let quote = server("/api/estimate")
</script>

{#if price.loading}
  <p>Loading price…</p>
{:else if price.error != ""}
  <p role="alert">{price.error}</p>
{:else if price.status == 200}
  <p>{price.data.unit} USD per seat</p>
{/if}
<button onclick={() => price.refresh()}>Refresh price</button>

<label>Seats <input type="number" bind:value={seats} /></label>
<button disabled={quote.loading} onclick={() => quote.call(seats)}>Get quote</button>
{#if quote.loading}
  <p>Calculating…</p>
{:else if quote.error != ""}
  <p role="alert">{quote.error}</p>
{:else if quote.status == 201}
  <output>{quote.data.total} USD for {quote.data.seats} seats</output>
{/if}
```

**Server**

```rust
use serde::Serialize;
use zidren_actions::{Context, Data, Result, invalid, json};

const UNIT: i64 = 12;

#[derive(Serialize)]
pub struct Quote {
    seats: i64,
    total: i64,
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({ "unit": UNIT }))
}

pub fn call(_: &Context, seats: i64) -> Result<Quote> {
    if !(1..=100).contains(&seats) {
        return Err(invalid("Choose 1 to 100 seats."));
    }
    Ok(Quote { seats, total: seats * UNIT })
}
```

Run `zidren check` and start or restart `zidren dev`. Open the printed URL. The page loads **12 USD per seat**. Enter **8** and click **Get quote** to see **96 USD for 8 seats**. Enter **0** and try again to see the validation message. In the browser's Network panel, the first call also fetches a CSRF token.

## Read the response

| Field | Meaning |
| --- | --- |
| `.loading` | True while waiting. A resource starts loading on mount. A server function waits for a call. |
| `.status` | HTTP status, or zero before a response, after invalidation or on a network failure |
| `.data` | Parsed JSON on success. A pending refresh can still have the previous value. |
| `.error` | Empty on success. A failed request uses the JSON `error` string when available, otherwise `Request failed`. |

Check loading and error before displaying a result. Editing the input leaves the last successful quote on screen until the next call. Display `quote.data.seats` alongside the total so it always describes the submitted value. When the response contains an array or nested fields, use `{#await}`. An ordinary reactive `{#if}` prepares both branches up front, before an array is available.

## Live search

Run `zidren dev` in `examples/launch` and open [the team directory](http://127.0.0.1:3015/people). Search for **Engineering** to see two people. Clear the search to reuse the original result. To add the same feature to your own project, save the client as `app/routes/people/page.zidren` and the server as `app/routes/api/people/api.rs`.

**Client**

```zidren
<script>
  let mut search = ""
  let people = resource("/api/people?q={search}", {
    debounce: 250,
    cache: 60
  })
</script>

<main>
  <h1>Launch team</h1>
  <label>Search by name or team
    <input type="search" bind:value={search} placeholder="Try Engineering" />
  </label>
  <div aria-live="polite">
    {#await people}
      <p role="status">Searching...</p>
    {:then data}
      {#each data as person (person.id)}
        <article><strong>{person.name}</strong><span>{person.team}</span></article>
      {:else}
        <p>No matching people.</p>
      {/each}
    {:catch error}
      <p role="alert">{error.message}</p>
      <button onclick={() => people.refresh()}>Retry</button>
    {/await}
  </div>
</main>
```

**Server**

```rust
use serde::Serialize;
use zidren_actions::{Context, Result, invalid};

#[derive(Serialize)]
pub struct Person {
    id: i64,
    name: &'static str,
    team: &'static str,
}

pub fn get(ctx: &Context) -> Result<Vec<Person>> {
    let query = ctx.query.get("q").unwrap_or_default().trim().to_lowercase();
    if query.chars().count() > 40 {
        return Err(invalid("Use up to 40 characters."));
    }
    let people = [
        (1, "Ada Kim", "Design"),
        (2, "Leon Rossi", "Engineering"),
        (3, "Mira Chen", "Marketing"),
        (4, "Noah Silva", "Engineering"),
    ];
    Ok(people
        .into_iter()
        .filter(|(_, name, team)| {
            name.to_lowercase().contains(&query) || team.to_lowercase().contains(&query)
        })
        .map(|(id, name, team)| Person { id, name, team })
        .collect())
}
```

The first GET starts on mount. Changing `search` cancels any older request immediately. For an uncached URL, the new GET starts after 250 milliseconds without further edits. A failed request shows the server message. **Retry** bypasses both the cache and the delay. Type more than 40 characters to try the validation error.

| Option | Unit | Default |
| --- | --- | --- |
| `debounce` | Milliseconds after the last parameter change | `0` |
| `cache` | Seconds to keep a successful result for a resolved URL | `0` |

The shorthand `resource("/api/people", 60)` sets only the cache duration. Use a declared string, integer or boolean for each placeholder. Zidren encodes values separately, so a search like `a & b` stays in one query parameter. For transformations declare `let term = derived(search.trim())` and interpolate `{term}`. Keep the first path segment fixed. Later segments can use bindings, as in `/api/projects/{id}`. Empty path values, slashes in path values and dot segments are rejected.

## Await a response

Use `{#await people}` for pending content, `{:then rows}` for the decoded JSON and an optional `{:catch error}` for failures. The names belong to their own branches. Only the active branch mounts. For an object containing an array, iterate `{#each result.items as row (row.id)}` in the success branch. An empty array is a successful response and uses `{:else}` inside the loop.

The error exposes `error.message` and `error.status`. Network failures have status zero. You can also await a `server()` binding. It renders no branch until you call it. After `invalidate()` a resource stays idle until you load it or change a parameter. Use hybrid or client rendering for interactive requests. For server-only pages use a loader.

## Render a list on first load

For a list of records, use the page loader. In a separate route, put the first block in `app/routes/people/page.zidren` and the second in `app/routes/people/server.rs`. Restart the dev server and open `/people`. The loader returns an array even when no records match.

**Client**

```zidren
<ul>
  {#each data.items as user (user.id)}
    <li>{user.name}</li>
  {:else}
    <li>No users yet.</li>
  {/each}
</ul>
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({ "items": [
        { "id": 1, "name": "Ada" },
        { "id": 2, "name": "Lin" }
    ] }))
}
```

## Cache and invalidation

For the second argument to `resource`, pass either a cache duration in seconds or an options object with `cache`, `debounce` and `poll`. All three options are off by default. The mounted page caches up to 64 resolved URLs, including their query strings. Inserting a new entry at capacity evicts the oldest entry. A page remount, including an enhanced form response, starts a new cache.

| Operation | Behavior |
| --- | --- |
| `price.load()` | Reuse a fresh cached response or request the URL again |
| `price.refresh()` | Evict the cached entry and start a fresh GET |
| `price.invalidate()` | Cancel the binding's pending request, evict its cache entry and clear its result without fetching |

A newer read on the same binding cancels the previous one. A successful server call clears the page cache. Displayed resources keep their current data until you reload or invalidate them. A second call on the same server binding is ignored while its POST is pending. Leaving the page cancels browser requests. A server operation that has already started can still finish.

## Poll for updates

Use `let jobs = resource("/api/jobs", { poll: 1000 })` for a status endpoint. The interval is in milliseconds, from 1000 to 2147483647. The first GET runs on mount. A poll bypasses the local cache and keeps the previous response visible during the request. Zidren skips ticks during pending requests or while the document is hidden, checks again on return and stops the timer when leaving the page.

## Match Rust arguments

`quote.call(seats)` sends `{"seats":8}` when the binding contains the integer 8. For `pub fn call(ctx: &Context, seats: i64, currency: String)`, use `quote.call(seats, currency)` with both bindings declared. Use local names once each. Assign expressions to a binding first. For a handler taking only the context, use `.call()`.

Arguments travel by name. Both `quote.call(currency, seats)` and `quote.call(seats, currency)` send the same keys. Define either `call` or `post` in one `api.rs`. Both handle POST.

## Check requests before running

Run `zidren check` after editing a Rust handler. The compiler reads the local `api.rs` files and checks your templates before invoking Cargo. The same checks run in `zidren build`, in development and in the editor.

Try these edits one at a time in the examples above.

| Change | Diagnostic |
| --- | --- |
| Replace `quote.call(seats)` with `quote.call()` | Expected `quote.call(seats)` |
| Initialize `seats` with `"3"` | Expected an integer, found a string |
| Write `quote.data.totla` | Unknown field. Available fields are `seats` and `total` |
| Write `person.department` in the search results | Unknown field. Available fields are `id`, `name` and `team` |

For `server()`, Zidren checks the names of all arguments and infers strings, booleans, integers, numbers and lists when possible. A project with local API routes also gets an error for a missing server route or a route without a POST handler.

For both `get` and `call`, return a struct that derives `Serialize` in the same `api.rs` to get field checks. Zidren follows nested records and lists through `.data`, `{:then}` and `{#each}`. Use JSON field names in templates. For example, `#[serde(rename_all = "camelCase")]` exposes `grand_total` as `grandTotal`. Explicit `rename` and skipped fields are respected.

A query such as `?q={search}` keeps the GET response type. A variable in the path itself can select different handlers, so the response stays dynamic. Field checks also stop at `Data`, imported structs and unsupported serialization rules. Ordinary `post` handlers validate their body at runtime.

The server still checks every submitted key and deserializes each value. Missing, extra or mistyped arguments return 422. A successful call returns 201. Keep range checks and permission checks in Rust.

## Sessions and errors

The browser sends the session cookie and automatically obtains the CSRF token for writes. Keep secrets in server code. The quote endpoint is public. For private data, check `ctx.require_user()?` and scope queries to that account. See [middleware](/docs/middleware.md) for route checks.

A 403 can mean a missing permission or an expired session. A 422 means the handler rejected the input. A 429 means the request limit was reached. Display the error and let the user retry when appropriate. For a runnable project with caching, shared state and validation, see [Launch](https://github.com/zidren-lab/zidren/tree/main/examples/launch).

# Handlers and forms

A route can pair `page.zidren` with `server.rs`. For an existing page, use `zidren make server /` or substitute its route. Zidren compiles the Rust module on the server. No database access code ships to the browser.

The generated `HttpContext` handler can process forms, set notices and use [cache and jobs](/docs/cache.md) without a database. The example below adds SQLite for persistent notes.

## Create a table

Put this in `database/migrations/001_notes.sql` before the first run.

```sql
CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    body TEXT NOT NULL
);
```

This small example is a shared notebook. Anyone who can reach the app can read and add notes. For private records, use the [Studio handlers](https://github.com/zidren-lab/zidren/tree/main/examples/studio/app/routes/server.rs), which check ownership on every task operation.

## Load and save notes

Save the following as `app/routes/notes/server.rs`.

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

#[derive(Deserialize)]
struct Note {
    body: String,
}

pub fn load(ctx: &Context) -> Result<Data> {
    let mut query = ctx.db.prepare("SELECT body FROM notes ORDER BY id DESC LIMIT 50")?;
    let notes = query.query_map([], |row| row.get::<_, String>(0))?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(json!({ "notes": notes }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "add" {
        return Err(Error::Forbidden);
    }
    let note: Note = form.parse()?;
    let body = note.body.trim();
    if !(1..=200).contains(&body.chars().count()) {
        return Err(invalid("Enter 1 to 200 characters."));
    }
    ctx.db.execute("INSERT INTO notes(body) VALUES (?1)", [body])?;
    Ok(())
}
```

## Submit a form

In the neighboring `page.zidren` file, display the loader output and submit the action.

```zidren
<form action={actions.add}>
  <label>Note <input name="body" maxlength="200" required /></label>
  <button>Add</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
<ul>{#each data.notes as note}<li>{note}</li>{/each}</ul>
```

The compiler supplies POST, an action name and a session-bound CSRF token. URL-encoded POST bodies are limited to 64 KiB. For [file uploads](/docs/storage.md#upload-a-file), declare a separate multipart action. Use `form.all` for repeated fields. Reserved fields and built-in auth actions still require single values. Return `Ok(())` to stay on the page, `invalid(...)` for a 422 validation response or `Error::Forbidden` for a 403. A read-only route can omit `action`.

Restart `zidren dev`, open `/notes`, and add a note. Submit a space to test validation.

## Action lifecycle

Action forms submit in place when JavaScript is available. The framework sends a single POST and patches the current page with the updated loader output, including validation errors. The compiled browser runtime preserves local state and resets it when the session rotates. The submitted form resets on success if its fields have not changed during the request. You can style the pending state with `form[aria-busy=true]`. Without JavaScript, the browser uses the normal redirect flow.

For lists that can move, [key each row](/docs/state.md) with a stable record ID. A stable HTML `id` can also help match existing elements.

The loader returns JSON. Template fields resolve at render time. Supported values include strings, booleans, signed integers, objects and lists. Null becomes empty text. Use `ctx.params` for route parameters and `ctx.db` for parameterized SQLite queries. The built-in form parser deserializes the body into a Rust struct.

## Field validation

Place these files in `app/routes/brief/`. Use the same name for all the channel checkboxes. An unchecked checkbox contributes no value. Server validation also runs for native form submissions.

**Client**

```zidren
<form action={actions.review}>
  <label>Project <input name="project" /></label>
  <small role="alert">{form.errors.project}</small>
  <fieldset>
    <legend>Channels</legend>
    <label><input type="checkbox" name="channel" value="Web" />Web</label>
    <label><input type="checkbox" name="channel" value="Mobile" />Mobile</label>
  </fieldset>
  <small role="alert">{form.errors.channel}</small>
  <button>Review</button>
  <output>{form.success}</output>
</form>
```

**Server**

```rust
use zidren_actions::{Context, Data, Error, Form, Result, Rule, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "review" {
        return Err(Error::Forbidden);
    }
    form.validate(&[
        ("project", Rule::Required),
        ("project", Rule::Count(1, 1)),
        ("project", Rule::Max(40)),
        ("channel", Rule::Count(1, 2)),
        ("channel", Rule::OneOf(&["Web", "Mobile"])),
    ])?;
    let project = form.get("project")?.unwrap_or_default().trim();
    ctx.success(format!("{project} · {}", form.all("channel").join(" + ")));
    Ok(())
}
```

Save the Client block as `page.zidren` and the Server block as `server.rs`. Restart development and open `/brief`. Submit the empty form to see both errors. Enter **Launch**, check both boxes and submit again to see **Launch · Web + Mobile**.

| Rule | What it checks |
| --- | --- |
| `Required` | At least one submitted value and no blank values after trimming |
| `Min(n)`, `Max(n)` | Character length of each submitted string, including whitespace |
| `Integer(low, high)` | Each value parses as an integer in the inclusive range |
| `OneOf(&["Web", "Mobile"])` | Every submitted value belongs to the allowed set |
| `Matches("password")` | The ordered values equal those of the named field |
| `Count(low, high)` | Number of submitted values, including duplicates, within the inclusive range |

Rules run in declaration order. `validate` returns `Error::Fields` with the first error per failing field. The page receives HTTP 422, a general `form.error` and individual `form.errors.name` strings. A field without an error renders an empty string. Pair per-value checks with `Required` or `Count` when a field must be present. Validate uniqueness separately if duplicates matter.

`form.all("channel")` returns a slice in submission order, empty when absent. `form.get("project")?` returns an optional string slice and rejects repeated values. `form.parse::<Input>()?` rejects repeated names anywhere in the form. Repeated `_csrf`, `_action` or built-in auth fields cause HTTP 400 before the handler runs.

## Declarative validation

In a page's `server.rs`, export `rules` alongside the existing `load` and `action` functions. Zidren validates the submitted values before dispatching the action.

```rust
use zidren_actions::Rule;

pub fn rules(name: &str) -> Vec<(&'static str, Rule<'static>)> {
    match name {
        "signup" => vec![("email", Rule::Required), ("email", Rule::Email)],
        _ => vec![],
    }
}
```

Render `{form.errors.email}` next to the input. The first failure for each field produces a 422 response. Use `Rule::Url` for an absolute HTTP or HTTPS address. Combine format checks with `Rule::Required` to reject empty input.

For the `signup` action, name the input `email` and submit the form to `{actions.signup}`. Keep database checks such as email uniqueness in your action.

## Redirect after an action

Use `ctx.redirect` to choose where a successful action takes the user. For example, the Studio account page signs the user out and sends them back to the welcome screen.

```rust
ctx.logout()?;
ctx.success("You signed out.");
ctx.redirect("/")
```

Use a root-relative path such as `/projects/42?tab=members`. Percent-encode spaces and non-ASCII characters. External URLs, fragments, backslashes and dot segments produce a validation error. Returning a validation error after choosing a destination keeps the form on the current page.

Native forms receive a 303 response. By default, the runtime loads hybrid and client destinations in the current document. Server-only destinations and projects with native navigation use a full page load. The destination uses its own query string. A route with a Rust loader can display the one-time message with `{form.success}`.

Try **Account** then **Sign out** in a guest workspace.

# JSON API routes

Run `zidren make api api/projects/[id]` in a project. Zidren creates `app/routes/api/projects/[id]/api.rs`. Start or restart `zidren dev`, then open `/api/projects/42`. The generated public GET handler returns `{"ok":true,"params":{"id":"42"}}`.

The generated handler uses `&HttpContext` and runs without a database in a new project. Use [the cache API](/docs/cache.md#cache-api) to share expiring values across requests. The database examples below use `&Context` and SQL migrations.

The route argument is the entire URL path. Use any prefix. Pages and APIs share route matching, so a static path wins over a parameter and two handlers cannot claim the same route pattern. API-only apps can omit pages. Run `zidren check` to see the registered paths and compile their Rust functions.

Use `let project = http("api/projects/42").get()` in a component to load the example route. See [the HTTP client](/docs/requests.md#http-client) for all five methods and [external APIs](/docs/requests.md#external-apis) for cross-origin requests. To check permissions before dispatch, add [middleware](/docs/middleware.md).

For Stripe callbacks, use a [signed webhook handler](/docs/payments/stripe.md#signed-webhooks) in its own API route. Zidren verifies the original request body before dispatch.

## Session and cache behavior

A native HTTP-only application can use `HttpContext` without a database. In a database build, `HttpContext` aliases `Context`. Both types use the same session handling in that build. See [automatic state selection](/docs/cache.md#automatic-selection).

Zidren sends the CSRF token in the `x-zidren-csrf` response header on a successful native JSON GET. A same-origin client can use that token for writes in the same session. Obtain a fresh token after a sign-in or sign-out. Keep session responses private. The [generated Vercel adapter](/docs/serverless.md#rust-api) uses a separate stateless request context.

## Query a model

Create the table and model from [Zidren ORM](/docs/orm.md). Save this handler in `app/routes/api/books/api.rs`. Restart the dev server and visit `/api/books?available=true`.

```rust
use crate::app::Book;
use zidren_actions::{Context, Data, Result, invalid, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let books = ctx.orm.model::<Book>();
    let rows = match ctx.query.get("available") {
        None => books.all()?,
        Some("true") => books.filter("available", true).all()?,
        Some("false") => books.filter("available", false).all()?,
        _ => return Err(invalid("Use available=true or available=false.")),
    };
    Ok(json!({"driver": ctx.orm.driver(), "books": rows}))
}
```

## Write typed JSON

This public example uses the notes table from [Handlers and forms](/docs/handlers.md). Anyone with access to the app can count and add notes. For private data, call `ctx.require_user()?` and scope each query to the user's ID as in Studio.

```rust
// app/routes/api/notes/api.rs
use serde::Deserialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Deserialize)]
pub struct Note {
    body: String,
}

pub fn get(ctx: &Context) -> Result<Data> {
    let count: i64 = ctx.db.query_row("SELECT count(*) FROM notes", [], |row| row.get(0))?;
    Ok(json!({"count": count}))
}

pub fn post(ctx: &Context, input: Note) -> Result<Data> {
    let body = input.body.trim();
    if !(1..=200).contains(&body.chars().count()) {
        return Err(invalid("Enter 1 to 200 characters."));
    }
    ctx.db.execute("INSERT INTO notes(body) VALUES (?1)", [body])?;
    Ok(json!({"id": ctx.db.last_insert_rowid(), "body": body}))
}
```

## Methods and signatures

Define only the methods the route supports. For `get` and `call`, return `Result<T>` with a serializable Rust type such as `Vec<Person>` or `Data`. See [request checks](/docs/requests.md#check-requests-before-running) for field completion and validation. Other methods return `Result<Data>`. Use `ctx.params` for path parameters and `ctx.query.get("status")` for query values. Share Rust helpers between handlers by defining them in `app/lib.rs` and importing them with `use crate::app;`.

| Rust function | HTTP method | Success |
| --- | --- | --- |
| `get(&Context)` | GET or HEAD | 200, no body for HEAD |
| `call(&Context, ...)` | POST with named arguments, instead of `post` | 201 |
| `post(&Context, T)` | POST | 201 |
| `put(&Context, T)` | PUT | 200 |
| `patch(&Context, T)` | PATCH | 200 |
| `delete(&Context)` | DELETE | 200 |

## Realtime endpoints

Each `api.rs` can define one GET handler. Choose `get` for JSON, [`websocket`](/docs/realtime.md#websocket-handler) for two-way text messages, [`sse`](/docs/realtime.md#sse-handler) for a one-way feed or [`stream`](/docs/realtime.md#streaming-html) for progressive HTML. The WebSocket handler returns `Result<Socket>`. Both streaming handlers return `Result<Stream>`.

## OpenAPI and Swagger UI

Set `openapi = true` at the top level of `zidren.toml` and restart the server. Visit `/openapi.json` for the OpenAPI 3.1 document and `/swagger` for Swagger UI. This exposes the route inventory. Swagger UI loads its assets from jsDelivr. The generator reads public handlers from `api.rs`, including named `call` arguments and bracket path parameters. Dynamic JSON and unsupported Rust types use open schemas. Existing authentication and CSRF requirements still apply to actual requests.

## Sessions and CSRF

For writes, send the session cookie and the `X-Zidren-CSRF` header from a successful API GET in the same session. Refresh both after sign-in or sign-out. For POST, PUT and PATCH, send `Content-Type: application/json` and a JSON body matching the public Rust type `T` derived with `Deserialize`. The request limit is 64 KiB.

## Send a request

With the public notes endpoint running on port 3000, use `curl` to save the session cookie and read the CSRF token. Send both with the POST request.

```sh
url="http://127.0.0.1:3000/api/notes"
jar=$(mktemp)
csrf=$(curl -fsS -c "$jar" -D - -o /dev/null "$url" |
  awk 'tolower($1) == "x-zidren-csrf:" { sub(/\r$/, "", $2); print $2 }')
curl -fsS -b "$jar" -H "X-Zidren-CSRF: $csrf" \
  -H "Content-Type: application/json" \
  -d '{"body":"First note"}' "$url"
rm -f "$jar"
```

The POST returns status 201 and the saved record. Send a blank body field to trigger validation. The Studio endpoints below additionally require a signed-in session.

## Error responses

Most handler errors use `{"error":"..."}`. `Error::Fields` returns 422 with an `errors` object. `Error::RateLimited` returns 429. Return `invalid(message)` for 422, `Error::Forbidden` for 403 or `Error::NotFound` for 404. The framework returns 400 for malformed JSON, 405 for unsupported methods, 413 for oversized requests and 415 for an unsupported content type. Internal errors return a generic 500 response.

## Try the Studio API

Start [Studio](/docs/sessions.md) and choose **Try the live demo**. In a second tab on the same origin, open `/api/tasks?status=open`. Change a task in the first tab and reload the JSON tab to see the result. Each session sees only its own account's tasks.

| Request | Body or filter |
| --- | --- |
| `GET /api/tasks` | Optional `status=open`, `done` or `all` |
| `POST /api/tasks` | `{"title":"Publish notes","category":"Product"}` |
| `GET /api/tasks/42` | Use an ID from the list |
| `PUT /api/tasks/42` | `{"title":"Review notes","category":"Design","done":false}` |
| `PATCH /api/tasks/42` | `{"done":true}` |
| `DELETE /api/tasks/42` | No body. Returns the deleted task. |

# Realtime and streaming

Use `websocket()` for two-way messages and `sse()` for a read-only feed. Declare them in a `.zidren` page and handle connections in `api.rs`. Zidren generates the browser code and manages each connection.

[Install Zidren](/docs/installation.md) to run the [native realtime example](https://github.com/zidren-lab/zidren/tree/main/examples/realtime). The page uses Zidren bindings for both connections.

## WebSockets and server-sent events

From the framework repository, run the example.

```sh
cd examples/realtime
zidren dev
```

Open the printed URL in two tabs. Send a message in one tab. Both tabs should display the same text twice, once from the socket and once from the event stream. The example uses both transports so you can compare them. A chat can use the socket alone. A notifications page can use SSE alone and publish updates from a Rust action.

## Connect the browser

Use [hybrid or client rendering](/docs/pages.md#rendering-modes). Each binding takes a fixed, root-relative path on the current origin. The form waits for both connections before enabling **Send**.

**app/routes/page.zidren**

```zidren
<script>
  let chat = websocket("/socket")
  let feed = sse("/feed")
  let mut message = ""
  fn send() {
    chat.send(message)
    message = ""
  }
</script>

<main>
  <h1>Live announcements</h1>
  <p>Open two tabs and send a message. Everyone on this server can read the feed.</p>
  <form onsubmit|preventDefault={send}>
    <input required maxlength="200" aria-label="Message" bind:value={message} />
    <button disabled={!chat.connected || !feed.connected}>Send</button>
  </form>
  <p role="status">{chat.error} {feed.error}</p>
  <p>WebSocket <output>{chat.data}</output></p>
  <p>Server events <output>{feed.data}</output></p>
</main>
```

## Connection state

| Binding | Meaning |
| --- | --- |
| `.connected` | True while the connection is open |
| `.loading` | True while connecting or reconnecting |
| `.data` | Latest text message, initially an empty string |
| `.error` | Current error message, initially an empty string |
| `.send(value)` | Send a text message over a WebSocket |

Sending while disconnected sets an error. Zidren does not queue messages for replay. A closed socket retries after 500 ms, doubling the delay up to 30 seconds. SSE uses the browser's EventSource retry behavior. Leaving the page closes both connections.

Use `zidren build` for deployment. Pages with realtime bindings require a running server and cannot be exported with `zidren build --static`.

## Share a channel

Declare a channel in `app/lib.rs` so both endpoints can use it. A Rust action in the same process can call `crate::app::NEWS.publish("Report ready")` to notify current subscribers.

**app/lib.rs**

```rust
use zidren_actions::Channel;

pub static NEWS: Channel = Channel::new();
```

The channel holds up to 64 messages for active subscribers. Slow readers can miss messages. New subscribers receive future updates only. Each server process has its own channel.

## WebSocket handler

The file path defines `/socket`. Zidren checks the browser origin and limits incoming messages to 64 KiB. The example trims each text message and rejects empty messages and messages longer than 200 characters. Return `Some(text)` to broadcast to every subscriber, including the sender, or `None` to discard the message.

**app/routes/socket/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Socket};

pub fn websocket(_ctx: &HttpContext) -> Result<Socket> {
    Ok(NEWS.socket(|text| {
        let message = text.trim();
        if message.is_empty() || message.chars().count() > 200 {
            return None;
        }
        Some(message.to_owned())
    }))
}
```

## SSE handler

The `/feed` endpoint subscribes to the same channel. Each accepted message updates `feed.data`. A page that only reads announcements can omit the socket and the form.

**app/routes/feed/api.rs**

```rust
use crate::app::NEWS;
use zidren_actions::{HttpContext, Result, Stream};

pub fn sse(_ctx: &HttpContext) -> Result<Stream> {
    Ok(NEWS.events())
}
```

## Middleware and access checks

Zidren resolves route parameters and runs [middleware](/docs/middleware.md) when a client connects. This example allows 30 connection attempts per peer over 60 seconds, shared across both endpoints. Opening one tab uses two attempts.

**app/middleware.rs**

```rust
use zidren_actions::{HttpContext, Request, Result};

pub fn handle(_ctx: &HttpContext, request: &Request) -> Result<()> {
    if matches!(request.route, "/socket" | "/feed") {
        request.limit("connections", 30, 60)?;
    }
    Ok(())
}
```

Use `&HttpContext` for lightweight handlers or `&Context` for sessions and database access. For a private feed, authorize each subscriber before returning a socket or stream. Middleware runs at connection time. Validate each incoming message in the socket closure and keep blocking work out of it. The example uses a single public channel, so every subscriber sees every accepted message.

## Streaming HTML

For a single progressive HTTP response, use a separate `stream` handler in `api.rs`. Return `zidren_actions::stream_html` and use a `data-reload` link to open the document. Escape user text with `zidren_actions::escape_html` before inserting it into HTML.

# Middleware

Use `app/middleware.rs` to check requests before they reach a page loader, form action or JSON handler. Zidren discovers the file automatically. The application can have a single public `handle` function here. It can call other Rust helpers.

Use `&HttpContext` for [database-free handlers](/docs/cache.md#automatic-selection) that only need request data and rate limits. The following example also checks accounts and roles, which require SQL.

For [native realtime endpoints](/docs/realtime.md#middleware-and-access-checks), middleware runs when the client connects. Apply limits to new connections here and validate individual messages in the WebSocket handler.

## Intercept requests

Save this as `app/middleware.rs` and restart the development server.

```rust
use zidren_actions::{Context, Request, Result, organizations::Role};

pub fn handle(ctx: &Context, req: &Request<'_>) -> Result<()> {
    if req.route == "/private" {
        ctx.require_user()?;
    }
    if req.route == "/admin" {
        ctx.require_role(Role::Admin)?;
    }
    if req.route == "/api/estimate" && req.method == "POST" {
        req.limit("quotes", 10, 60)?;
    }
    Ok(())
}
```

Middleware runs before matched application pages and APIs. It receives the route pattern, decoded path, method, headers and socket peer. Static assets and reserved framework endpoints bypass it. The fixed window above allows ten requests per peer per minute in this server process. A reverse proxy can make multiple visitors share one peer. Use [organization transactions](/docs/authentication/organizations.md#protect-application-data) to recheck access when writing.

Use `req.route` to match a pattern such as `/projects/[id]` and `req.path` for the decoded URL path such as `/projects/42`. Read the parameter through `ctx.params`. Returning `Ok(())` continues to the handler. `require_role` checks the minimum role in the active organization, so an owner also passes an admin check. A missing session or insufficient role produces HTTP 403.

The limiter counts requests by bucket name and peer IP. Routes using the same bucket share the counter. Requests over the maximum return HTTP 429. Restarting a process clears its counters. Use a shared gateway for a limit across multiple processes.

## Test a protected route

Run `zidren dev` in `examples/launch` and open [the private page](http://127.0.0.1:3015/private) in a new browser session. Expect 403. Open [the planner](http://127.0.0.1:3015/) and submit eleven quotes in under one minute. Wait for each result before clicking again. The eleventh request returns 429. Refreshing the price uses GET, so it remains available.

The demo protects `/private` and limits quotes. The additional `/admin` rule above shows how to require an active [organization](/docs/authentication/organizations.md) with an admin or owner role.

# Rust Context

Every native route receives a `Context`. Page loaders and [API methods](/docs/api.md) take `&Context`. A page action receives `&mut Context`, an action name and a `&Form`.

The CLI generates `HttpContext` for HTTP-only handlers. It supports parameters, queries, forms, redirects, notices, cache and jobs. SQL, account, storage and payment helpers are available in [database builds](/docs/cache.md#automatic-selection).

## Request data

| Field or method | Result |
| --- | --- |
| `ctx.params.get("id")` | Optional decoded string from a dynamic route segment |
| `ctx.query.get("q")` | First decoded query value or None |
| `ctx.query.all("tag")` | All values in request order, including duplicates |
| `ctx.user.as_ref()` | Optional signed-in identity with id and email |
| `ctx.jobs().schedule_status(key)?` | [Read application-wide schedule metadata](/docs/scheduler.md#read-schedule-status) |
| `ctx.mail()` | [Send text, HTML or a template with dynamic props](/docs/mail.md#send-from-rust) |
| `ctx.mail_enabled()`, `ctx.mail_preview()` | Check delivery configuration and [local preview mode](/docs/mail.md#local-inbox) |
| `ctx.cache()` | [Read, replace and expire JSON values](/docs/cache.md#cache-api) in memory, Redis or SQL |
| `ctx.jobs()` | [Queue jobs and read their status](/docs/jobs.md#read-and-control-jobs) |
| `ctx.payments()` | [Plan checks and limits](/docs/payments/stripe.md#plan-access-and-limits) for individuals and organizations |
| `ctx.stripe()` | [Stripe Checkout, billing and subscriptions](/docs/payments/stripe.md#rust-api) for the current account |
| `ctx.db` | Local SQLite connection for [direct SQL](/docs/database.md) in the default storage mode |
| `ctx.orm` | [Model queries](/docs/orm.md) on the configured driver |
| `ctx.orm.driver()` | sqlite, postgres, mysql or mariadb |

For `app/routes/api/tasks/[id]/api.rs`, the ID comes from the URL. This example uses the local Studio schema. Check the owner in the SQL query so another user's task cannot be read.

```rust
use zidren_actions::{Context, Data, Error, Result, json};
use zidren_actions::rusqlite::OptionalExtension;

pub fn get(ctx: &Context) -> Result<Data> {
    let owner = ctx.require_user()?.id;
    let id: i64 = ctx.params["id"].parse().map_err(|_| Error::NotFound)?;
    let title: String = ctx.db.query_row(
        "SELECT title FROM tasks WHERE owner=?1 AND id=?2",
        (owner, id),
        |row| row.get(0),
    ).optional()?.ok_or(Error::NotFound)?;
    Ok(json!({"id": id, "title": title}))
}
```

## Identity and mail

| Method | Behavior |
| --- | --- |
| `ctx.require_user()?` | Return the identity or fail with 403 |
| `ctx.require_role(Role::Admin)?` | Require an admin or owner in the active [organization](/docs/authentication/organizations.md) |
| `ctx.auth().get_session()?` | Return an optional session with the user, email verification and guest status |
| `ctx.auth().providers()` | Return the enabled sign-in options for a page |
| `ctx.auth().list_sessions()?` | [List active sessions](/docs/sessions.md#manage-active-sessions) for the current account |
| `ctx.auth_mut().revoke_session(&id)?` | End one other session by its public ID |
| `ctx.auth_mut().revoke_other_sessions()?` | End every other active session and return the count |
| `ctx.auth_mut().change_password(current, new)?` | [Change a password](/docs/authentication/email-password.md#change-password) and rotate the session |
| `ctx.auth_mut()` | [Register, sign in and sign out](/docs/authentication/email-password.md) in a form action |
| `ctx.is_guest()?` | Check whether this identity belongs to a guest |
| `ctx.register(email, password)?` | Create an account and sign in |
| `ctx.login(email, password)?` | Check credentials and rotate the session |
| `ctx.guest()?` | Start a guest workspace from a signed-out session |
| `ctx.logout()?` | End the session and delete guest records |
| `ctx.mail_enabled()` | Check whether delivery or local preview is enabled |
| `ctx.mail_preview()` | Check whether mail is written to the local inbox |
| `ctx.request_verification()?` | Request a code for the current registered user |
| `ctx.verify_email(code)?` | Redeem a verification code |
| `ctx.email_verified()?` | Check the current email's verification state |
| `ctx.request_password_reset(email)?` | Request a password recovery code |
| `ctx.reset_password(code, password)?` | Redeem a code while signed out and revoke existing sessions |

Session changes and mail requests belong in actions. See [authentication](/docs/authentication.md) for the complete flow.

## Forms and responses

Use [field validation](/docs/handlers.md#field-validation) with `form.validate` and `form.errors.name`. Read a single optional value with `form.get("name")?` or all checkbox values with `form.all("channel")`.

Use `form.parse::<Input>()?` with a Rust type deriving `serde::Deserialize`. The template sees loader output as `data`, validation feedback as `form.error` and success feedback as `form.success`. The compiler supplies the CSRF field for action forms.

- Return `Err(invalid("Check the title."))` from an action for a 422 validation error.
- Set `ctx.success("Saved.")` for one-time feedback.
- Return `ctx.redirect("/projects")` to [choose the next page](/docs/handlers.md#redirect-after-an-action).

## Shared Rust code

Declare shared models, input structs and helpers in `app/lib.rs`. Expose the items you need with `pub` and import them in `server.rs` or `api.rs` through `use crate::app;`. Keep access checks in shared helpers when several routes operate on the same records.

# SQLite and migrations

Use `ctx.db` for direct SQLite access. For portable Rust models or remote PostgreSQL, MySQL and MariaDB, see [Zidren ORM](/docs/orm.md).

## Choose a SQLite file

Leave `ZIDREN_AUTH_STORAGE` and `ZIDREN_DATABASE_URL` unset for the SQLite ORM driver. The default file is `.zidren/app.sqlite3`. Both `ctx.db` and the local ORM use the path in `ZIDREN_DB`. Set it before migration and serving. Run this inside a [database build](/docs/cache.md#automatic-selection). Use `state = "database"` to enable SQL explicitly.

```sh
set -a
ZIDREN_DB="./database/app.sqlite3"
set +a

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

# Cache and server state

Write HTTP handlers, background jobs and schedules in Rust. A project that uses only `HttpContext` can start with `zidren dev` without creating a database, installing a service or running migrations.

Use `ctx.cache()` to store application values. A cache hit here still runs the handler. For a public response that can be served without invoking Rust, see [HTTP caching on Vercel](/docs/serverless/vercel.md#api-latency-and-caching). The [GitHub Actions build cache](/docs/serverless/vercel.md#when-rust-recompiles) stores build inputs and executables separately.

## Try the demo

Run the [cache playground](https://github.com/zidren-lab/zidren/tree/main/examples/state) from the framework checkout.

```sh
cd examples/state
zidren dev
```

Open [localhost:3021](http://127.0.0.1:3021/). Click **Queue sample** and watch the worker cache a result for 20 seconds. **Clear cache** removes it immediately. A recurring job writes a new sample every 30 seconds. All visitors see the same public sample.

## Choose a driver

Set one project-wide option in `zidren.toml` for the cache, [background jobs](/docs/jobs.md) and [schedule timing](/docs/scheduler.md). Keep handler code and schedule definitions in the application.

```toml
state = "memory"
```

| Value | Where state lives | Production worker |
| --- | --- | --- |
| `"memory"` | RAM inside one server process. Restarting clears values, jobs and schedule progress | Embedded in each server |
| `"database"` | SQLite by default, or PostgreSQL, MySQL or MariaDB with [unified storage](/docs/orm.md#unified-storage) | Separate process |
| `"redis"` | Shared Redis instance. Retention depends on its persistence and eviction settings | Separate process |

Restart development or rebuild after editing the option. Changing drivers does not transfer queued jobs or cache entries. Drain pending work before switching.

### Automatic selection

- The CLI generates `HttpContext` for `zidren make api`, `zidren make server` and `zidren make jobs`. Use it on each public handler, including middleware. These apps default to memory. Memory and Redis builds without database features omit SQLite and SQLx.
- Existing handlers using `Context` default to database storage. To make a simple project database-free, use `HttpContext` throughout or explicitly select memory or Redis. A database-free build has no ORM, SQL, account or payment methods.
- Templates with authentication or private uploads, Stripe webhooks and SQL migrations enable database support. In these apps, `state = "redis"` or `state = "memory"` still moves the cache, queue and schedule timing to the chosen driver. Accounts, payment records, upload metadata and application tables remain in SQL. For Rust-only account or ORM handlers without those signals, use `Context` with the default settings or select `"database"`.
- Development applies local SQLite migrations automatically. Apply remote migrations explicitly. For deployed database builds, run `./dist/zidren-app migrate` before serving. Skip database commands entirely in HTTP-only memory and Redis builds.

## Cache API

Save this public endpoint in `app/routes/api/banner/api.rs`. The first request stores the banner for a minute. Subsequent requests reuse it until expiry or invalidation.

```rust
use zidren_actions::{Data, HttpContext, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    let cache = ctx.cache();
    if let Some(banner) = cache.get("public:banner")? {
        return Ok(banner);
    }
    let banner = json!({"title": "Welcome to Zidren"});
    cache.put("public:banner", banner.clone(), 60)?;
    Ok(banner)
}
```

| Call | Result |
| --- | --- |
| `ctx.cache().get(key)?` | `Option<Data>`. Missing or expired keys return `None` |
| `ctx.cache().put(key, value, seconds)?` | Replace a JSON value and set a new expiry, from 1 second to 30 days |
| `ctx.cache().forget(key)?` | Remove the key. Succeeds if it is already absent |
| `ctx.cache().driver()` | `"memory"`, `"database"` or `"redis"` |

Use keys of 1 to 256 bytes and values of at most 16 KiB of serialized JSON. Keys are application-wide. Check authorization and include a trusted account or tenant ID in private keys. Concurrent misses can compute the same value twice. Treat a storage error separately from a cache miss.

## Redis setup

Set `state = "redis"` and supply these environment variables to both the server and worker. This example uses a local Redis instance. Use a disposable instance for development.

```sh
ZIDREN_REDIS_URL=redis://127.0.0.1:6379/ \
ZIDREN_REDIS_PREFIX=playground_dev \
zidren dev
```

Use a Redis server supporting `GETDEL`, `TIME` and transactions with `WATCH`. Remote connections require `rediss://` with certificate verification. Keep credentials in the process environment. The prefix accepts 1 to 64 ASCII letters, digits, underscores or hyphens. Use a different prefix for every application, environment and identity database. Change it when replacing a database. A connection failure surfaces an error instead of silently switching to memory.

## Worker behavior and limits

- With memory, start just the web server. Each replica runs its own schedules and has its own queue. Separate worker and `schedule run` commands cannot share that process. Use a single replica or switch to shared storage.
- With Redis or SQL, development starts a worker unless `ZIDREN_WORKER=0`. In production, run `./dist/zidren-app worker` alongside the server when the project defines jobs. Use the same settings for both processes.
- Memory stores at most 4096 cache entries and one-time notices combined. Memory and Redis keep at most 256 job records, discarding finished records first. Dispatch returns `Error::RateLimited` when all slots are active. Redis stores queue and schedule progress together in a single transactionally updated JSON value. Use it for modest queues. Choose SQL for a larger job history.
- HTTP-only apps use a separate browser cookie with a one-hour lifetime for form protection and job ownership. Clearing it loses access to that browser's job statuses. Use account authentication for private operations. Middleware request limits remain local to each process.

# Mail and email templates

Create an email in a single `.zidren` file. Pass props from a Rust action or job and send it through the local inbox or SMTP. Email templates work without a database.

## Create a template

Run this in a Zidren project. Choose any name with 1 to 64 ASCII letters, digits, hyphens or underscores.

```sh
zidren make mail welcome
zidren dev
```

Open [the welcome preview](http://127.0.0.1:3000/_zidren/mail/welcome) on your development port. Change `app/emails/welcome.zidren`, save and refresh the preview. The generator preserves existing files. Run it again with a different name to add another email.

```zidren
<script>
  prop name = "Alex"
  prop workspace = "Zidren"
</script>

<zidren:mail subject={"Welcome to " + workspace} text={"Hello, " + name + "!"} />

<div style="font-family: Arial, sans-serif">
  <h1>Hello, {name}!</h1>
  <p>Your workspace in {workspace} is ready.</p>
</div>
```

The `subject` attribute is required. Add `text` for readers that prefer plain text. The markup below it becomes the HTML part of the message. Zidren renders the template on the server and escapes interpolated text. No browser runtime goes into the email.

## Send from Rust

Use the filename without its extension. This helper can live in `app/lib.rs`. Call it from a server action or job after checking permissions.

```rust
use zidren_actions::{HttpContext, Result, json};

pub fn welcome(ctx: &HttpContext, address: &str, name: &str) -> Result<()> {
    ctx.mail()
        .to(address)
        .send_template("welcome", json!({
            "name": name,
            "workspace": "Field notes"
        }))
}
```

The second argument can also be a Rust struct with `#[derive(serde::Serialize)]`. Pass only the fields the email needs. Top-level props must match the template. An omitted prop uses its declared default. A required prop without a value, an unexpected key or an unknown template returns an error before delivery.

Choose the template and recipient on the server. Use a verified account address or an approved destination. Protect any user-triggered send with authorization and request limits. Sending on page load can repeat on refresh or navigation.

## Dynamic props

Use objects, lists, conditions and loops just like in a page. For example, save this as `app/emails/receipt.zidren`.

```zidren
<script>
  prop customer
  prop items
  prop paid = false
</script>

<zidren:mail subject={"Receipt for " + customer.name} />
<h1>Thank you, {customer.name}!</h1>
{#each items as item}
  <p>{item.quantity} x {item.title}</p>
{:else}
  <p>No items yet.</p>
{/each}
{#if paid}<p>Payment received.</p>{/if}
```

Create `app/emails/receipt.json` next to it to supply sample data for [the receipt preview](http://127.0.0.1:3000/_zidren/mail/receipt).

```json
{
  "customer": { "name": "Alex" },
  "items": [{ "quantity": 2, "title": "Field notes" }],
  "paid": true
}
```

The preview reads the sample file on each visit. Use fictional data. Without a sample it uses an empty object, so templates with defaults work immediately. When sending, pass actual data explicitly.

```rust
ctx.mail().to(address).send_template("receipt", json!({
    "customer": { "name": "Mara" },
    "items": [{ "quantity": 1, "title": "Desk calendar" }],
    "paid": true
}))?;
```

Use strings for formatted prices and dates. The renderer accepts signed integers, booleans, text, lists and objects. Keep styles inline for email clients or add a scoped `<style>` block at the end. Use absolute HTTPS links and validate any dynamic URL. Interactive bindings, events, external scripts, form actions and imports of page components are unavailable in email templates.

## Try the demo

From the framework checkout, run the [mail example](https://github.com/zidren-lab/zidren/tree/main/examples/mail).

```sh
cd examples/mail
zidren dev
```

Open [localhost:3022](http://127.0.0.1:3022/). Edit the name, choose immediate delivery or a background job and click **Send preview**. Run `zidren mail` in another terminal in the example directory. The demo sends only to the local inbox. Open the [welcome](http://127.0.0.1:3022/_zidren/mail/welcome) and [receipt](http://127.0.0.1:3022/_zidren/mail/receipt) templates to see their sample props.

## Local inbox

- `zidren dev` on loopback captures messages in `.zidren/mail/` and ignores SMTP credentials. Development delivery is off on other bind addresses.
- `zidren mail` shows application and account messages from the last 15 minutes. A subsequent delivery removes expired previews. Keep the directory private because account emails may contain verification codes.
- `/_zidren/mail/<name>` renders only the selected template with sample props on loopback in development. It never sends mail or serves inbox files. External images and scripts are blocked in this preview.
- `ctx.mail_enabled()` reports whether a transport is configured. `ctx.mail_preview()` identifies the local inbox. Production builds embed the compiled templates. Rebuild the app after editing them.

## Direct messages

Send a one-off message without a template. Supply text, trusted HTML or both. Use `zidren_actions::escape_html` when interpolating untrusted text into hand-written HTML.

```rust
ctx.mail()
    .to("alex@example.org")
    .reply_to("support@example.org")
    .subject("Your export is ready")
    .text("Download your report from the dashboard.")
    .html("<p>Download your report from the dashboard.</p>")
    .send()?;
```

Send to one bare email address per message. Subjects must be one line of 1 to 255 bytes. Text and HTML together may use up to 256 KiB. When using `send_template`, `subject()` and `text()` override the template values. The template supplies the HTML.

## SMTP delivery

Set the following environment variables for the production server and any workers. With none set, delivery is disabled. Partial configuration fails at startup.

| Variable | Value |
| --- | --- |
| `ZIDREN_SMTP_HOST` | SMTP hostname without scheme or port |
| `ZIDREN_SMTP_USER` | SMTP username |
| `ZIDREN_SMTP_PASSWORD` | SMTP password or provider credential |
| `ZIDREN_MAIL_FROM` | Bare sender address authorized by the provider |
| `ZIDREN_SMTP_TLS` | Optional. `implicit` uses TLS from connect on port 465. `starttls` requires a TLS upgrade on port 587 |
| `ZIDREN_SMTP_PORT` | Optional port override from 1 to 65535 |
| `ZIDREN_SMTP_CA` | Optional path to an additional trusted PEM certificate for a private relay |

Keep credentials outside source control and browser code. Both modes verify the relay certificate. Application sends wait for SMTP acceptance. Acceptance does not guarantee inbox delivery. A rejected message returns an error. For slower operations, send inside a [background job](/docs/jobs.md) and propagate errors with `?` for retries. A retry after an interrupted connection can send a duplicate. Pass record IDs to durable jobs and reload the data before sending.

Account verification, password recovery and invitations keep their own bounded, in-process queue. They use the same SMTP configuration. Custom templates apply to explicit `send_template` calls.

When the web server or a worker receives Ctrl+C or SIGTERM, it stops accepting new account emails and drains messages already accepted by the mail queue before exiting. Keep the supervisor's shutdown timeout longer than the SMTP connection timeout when account emails must be delivered during a deploy.

# Background jobs

Use `ctx.jobs()` to queue work that can finish after a response. An application worker runs your Rust handler and saves its result. Choose [memory, Redis or SQL](/docs/cache.md#choose-a-driver) in `zidren.toml`. A project with only `HttpContext` handlers can run jobs entirely in RAM.

For recurring tasks, [define a schedule](/docs/scheduler.md) using intervals or UTC calendar times.

## Try the demo

From the framework checkout, run the [text analyzer](https://github.com/zidren-lab/zidren/tree/main/examples/jobs).

```sh
cd examples/jobs
zidren dev
```

Open [localhost:3018](http://127.0.0.1:3018/) and create an account. Enter a paragraph, select **Simulate a failed first attempt** and click **Queue analysis**. The report should complete on attempt two. Type a new draft while it runs. The job list updates in place. Choose **In 30 seconds** to try cancelling a queued report.

## Create a handler

Run this command once from an existing Zidren project.

```sh
zidren make jobs
```

It creates `app/jobs.rs` with a `count_words` handler. Add more job names in the same match. Restart development after changing Rust code.

```rust
use zidren_actions::{Data, HttpContext, Job, Result, invalid, json};

pub fn handle(_ctx: &HttpContext, job: &Job) -> Result<Data> {
    match job.name.as_str() {
        "count_words" => {
            let text = job.payload["text"].as_str()
                .ok_or_else(|| invalid("Missing text."))?;
            Ok(json!({"words": text.split_whitespace().count()}))
        }
        _ => Err(invalid("Unknown job.")),
    }
}
```

Workers receive a fresh context without a browser session. Use `ctx.cache()` for expiring values. Database builds also provide `ctx.orm` for application data. The job carries `id`, `name`, `user_id`, `payload`, `attempt` and `max_attempts`. Recheck the submitting user's access to protected records before processing them.

## Dispatch a job

Add this form to an authenticated page and the Rust code to its adjacent `server.rs`. Choose the job name and settings on the server. Validate inputs and apply request limits before dispatching.

**Client**

```zidren
{#if auth.signed_in}
  <form action={actions.analyze}>
    <label>Text <textarea name="text" required></textarea></label>
    <button>Count words</button>
  </form>
  <p>{form.success}</p>
  <p role="alert">{form.error}</p>
{/if}
```

**Server**

```rust
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    ctx.require_user()?;
    if name != "analyze" {
        return Err(Error::Forbidden);
    }
    let text = form.get("text")?.unwrap_or_default().trim();
    if text.is_empty() || text.len() > 2000 {
        return Err(invalid("Enter up to 2000 bytes of text."));
    }
    let id = ctx.jobs().dispatch("count_words", json!({"text": text}))?;
    ctx.success(format!("Queued {id}"));
    Ok(())
}
```

Each call creates a new job. The returned ID confirms that Zidren has queued the work. Use the job status to check for completion.

## Delay and retry

```rust
let id = ctx.jobs()
    .delay(30)
    .attempts(4)
    .dispatch("count_words", json!({"text": text}))?;
```

- `delay(seconds)` sets the earliest start time, from 0 to 2592000 seconds (30 days). The default is immediate.
- `attempts(total)` includes the first run. The default is 3 and the allowed range is 1 to 10.
- Returning an error queues another attempt after 2 seconds, then 4, then 8 and so on. The last unsuccessful attempt marks the job as failed.
- Names accept 1 to 80 ASCII letters, digits, dots, underscores or hyphens. JSON input and output each have a 16 KiB limit. Oversized input fails at dispatch. Invalid or oversized output counts as a failed attempt.

## Read and control jobs

HTTP-only apps scope job history to a browser cookie that expires in one hour. The worker receives `user_id: None`. Keep sensitive work behind authentication.

In database builds, a caller can only see or change jobs owned by their account, including when using RAM or Redis for jobs. Guest identities are rejected. Calls to `dispatch` with no signed-in identity create unowned jobs for server workflows. Guard user-facing actions with `ctx.require_user()?` to prevent anonymous submissions.

| Rust call | Behavior |
| --- | --- |
| `ctx.jobs().recent()?` | Return the 25 most recent jobs for the current browser or account |
| `ctx.jobs().get(id)?` | Read a single job, including its JSON output |
| `ctx.jobs().cancel(id)?` | Cancel a queued job, including one waiting for a retry |
| `ctx.jobs().retry(id)?` | Requeue a failed job with the same ID and reset its attempt count |

Each `JobStatus` contains `id`, `name`, `status`, `attempts`, `max_attempts`, `created` in Unix seconds and `output`. The status is `queued`, `running`, `completed`, `failed` or `cancelled`. Input payloads and handler errors stay out of status responses. Return only output safe for the owner to read.

## Live status

Put this component inside the signed-in branch of a hybrid or client page. Add the GET handler to `app/routes/api/jobs/api.rs`. The browser polls once per second while visible, skips overlapping requests and stops when the page unmounts.

**Client**

```zidren
<script>
  let jobs = resource("/api/jobs", { poll: 1000 })
</script>

{#await jobs}
  <p>Loading jobs...</p>
{:then rows}
  {#each rows as job (job.id)}
    <p>{job.name} / {job.status}</p>
  {:else}
    <p>No jobs yet.</p>
  {/each}
{:catch problem}
  <p role="alert">{problem.message}</p>
{/await}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    Ok(json!(ctx.jobs().recent()?))
}
```

## Run workers

When `app/jobs.rs` exists, `zidren dev` starts a worker automatically. With memory, the worker stays inside the web server in both development and production. Stopping the process discards its queue.

With Redis or SQL, set `ZIDREN_WORKER=0` to run a separate development worker. These commands require shared storage.

- `zidren worker` compiles the project and processes jobs continuously.
- `zidren worker --once` handles at most one due job and exits, including when nothing is due. A recorded failure or scheduled retry counts as a processed attempt. Inspect job status for its result.

## Production

Run `zidren build`. Apply migrations only if the application uses SQL. Start the web server. For a memory queue, this also starts the worker. For a Redis or SQL queue, supervise a separate worker alongside the web server.

Here is the complete sequence for the SQL demo. Run the server and worker in separate terminals.

```sh
zidren build
./dist/zidren-app migrate
```

```sh
./dist/zidren-app
```

```sh
./dist/zidren-app worker
```

Use `zidren-app.exe` on Windows. The standalone worker also accepts `--once`. Every process must use the same [driver settings](/docs/cache.md#choose-a-driver). The database driver uses the SQLite database selected by `ZIDREN_DB`. With `ZIDREN_AUTH_STORAGE=orm`, the queue shares PostgreSQL, MySQL or MariaDB with the identity tables.

> **Delivery guarantees** A worker claims one job at a time for five minutes. A crash or a longer execution can cause a second worker to run the job again. The old attempt cannot overwrite the new claim. Design side effects to be idempotent using the job ID and split longer work into shorter steps.

Workers clean up finished records after seven days. [Memory and Redis queues](/docs/cache.md#worker-behavior-and-limits) can drop finished records earlier to stay within the 256-record limit. Completion and cancellation clear the input immediately. Failed jobs retain input for manual retries. Keep secrets, session tokens and large files out of the payload. Pass record IDs and look up current data in the handler.

### Shutdown behavior

The web server and standalone worker handle Ctrl+C and SIGTERM gracefully. A job that is already running is allowed to finish before the process exits. With Redis or SQL, unclaimed jobs remain available for the next worker. Memory queues are in-process and are lost when the process exits.

# Task scheduling

Use `app/schedule.rs` to queue recurring [background jobs](/docs/jobs.md) in Rust. Workers keep the next due time in [memory, Redis or SQL](/docs/cache.md#choose-a-driver) and check it between jobs. No external scheduler is required.

## Try the demo

Run the [scheduler example](https://github.com/zidren-lab/zidren/tree/main/examples/scheduler) from the framework checkout.

```sh
cd examples/scheduler
zidren schedule list
zidren dev
```

This demo runs in RAM. Restarting resets its counts. Open [the dashboard](http://127.0.0.1:3019/). Watch the heartbeat count increase every ten seconds. Close the tab, wait a few seconds and reopen it. The worker keeps running while the server is up. The example also schedules a daily report and a Monday report.

## Create a schedule

Start in an existing Zidren project. Skip the first command if you have a job handler.

```sh
zidren make jobs
zidren make schedule
zidren dev
```

The generators preserve existing files. The generated handler in `app/jobs.rs` handles `count_words`. Each entry in `app/schedule.rs` calls the handler by name and passes JSON input. This example uses the same handler for three schedules.

```rust
use zidren_actions::{Result, Schedule, json};

pub fn schedule(plan: &mut Schedule) -> Result<()> {
    plan.job("count_words", json!({"text": "Hello Zidren"}))
        .key("sample")
        .every(60)?;

    plan.job("count_words", json!({"text": "Daily example"}))
        .key("daily")
        .attempts(4)
        .daily_at("09:00")?;

    plan.job("count_words", json!({"text": "Monday example"}))
        .key("weekly")
        .weekly_at(1, "09:00")
}
```

Keep the registration function free of side effects. It also runs when the binary lists schedules or runs migrations. Restart the development server after editing Rust. For production, rebuild the executable and restart every worker with the same configuration.

## Timing rules

| Method | First due time |
| --- | --- |
| `.every(60)` | 60 seconds after the first scheduler check. Accepts 1 to 2592000 seconds |
| `.daily_at("09:00")` | The next 09:00 UTC |
| `.weekly_at(1, "09:00")` | The next Monday at 09:00 UTC. Use 1 for Monday through 7 for Sunday |

Calendar times use a 24-hour `HH:MM` clock in UTC throughout the year. Registration selects the next strictly future time. A busy worker can dispatch late. Further runs stay aligned with the original schedule.

The key defaults to the job name. Give each schedule a stable, unique key with `.key("daily")`. Use 1 to 80 ASCII letters, digits, dots, underscores or hyphens. The same rules apply to names. Duplicate keys, invalid times, invalid attempt limits and oversized payloads fail registration. The default is three attempts per job. Use `.attempts(1)` to disable retries.

## Run and inspect

Use `zidren schedule list` with any driver. In memory mode, the web server runs the schedule itself. Each replica has a separate timer. The other three commands require Redis or SQL.

| Command | Behavior |
| --- | --- |
| `zidren schedule list` | Validate definitions and print keys, job names, timing and attempt limits without opening the database or printing inputs |
| `zidren schedule run` | Register new schedules, enqueue due jobs and exit. The first call can report zero |
| `zidren worker --once` | Check schedules and process at most one due job from the queue |
| `zidren worker` | Check schedules and process jobs continuously |

In development, `zidren dev` starts the worker automatically. For Redis or SQL, set `ZIDREN_WORKER=0` to run a separate development worker. In production, these shared drivers require a separate worker. The following example uses SQL. Skip the migration for Redis apps without a database.

```sh
zidren build
./dist/zidren-app migrate
./dist/zidren-app schedule list
./dist/zidren-app worker
```

On Windows use `zidren-app.exe`. To enqueue due work from an external timer use `./dist/zidren-app schedule run`. Keep a worker running to process the queue. All processes must share the [same storage settings](/docs/jobs.md#production).

## Restarts and overlap

- Memory restarts from the next future occurrence after startup. For shared scheduling across replicas, configure Redis or SQL.
- Redis and SQL workers save the job and advance its next due time in one transaction. Multiple workers can check the same schedule concurrently when they share the store and definitions.
- When schedule state survives downtime, the worker enqueues at most one job per overdue key. When the previous job is still queued, running or waiting for retry, it skips the missed occurrences.
- If the queue survives a crash, another worker can retry the same job after a five-minute lease expires. Use the job ID to make external effects idempotent.
- Changing the interval or calendar time recalculates the next occurrence. Changing input or attempts applies to future jobs. Existing jobs keep their original values.
- Removing a definition stops future dispatches once all workers use the new build. Its next due time stays in the selected store until the state is cleared. Reusing the same key and timing resumes that schedule. Choose a new key for an independent schedule.

## Read schedule status

```rust
let state = ctx.jobs().schedule_status("daily")?;
if let Some(row) = state {
    println!("Next UTC timestamp {} / queued {}", row.next_at, row.dispatches);
}
```

The result is `None` before the first check. `ScheduleStatus` includes the current time from the selected store `now`, the next due time `next_at`, the number of jobs queued `dispatches`, the previous job's creation time `last_at` and its `last_status`. Times are Unix seconds. The two optional fields are empty before the first run and after the last job record expires.

Scheduled jobs run without a user session. They stay out of per-account job history. Schedule metadata is application-wide. Authorize access in your Rust handler and choose keys on the server before sharing any fields with a browser. The demo exposes only three public example schedules and uses [polling](/docs/requests.md#poll-for-updates) to update their status.

# Authentication

Use `auth` directly in a page, layout or component. Zidren supplies the session, form actions and provider links. You can start with just a `.zidren` page and use the same session in Rust handlers.

## Start with Studio

```sh
zidren new dashboard --template studio
cd dashboard
zidren dev
```

Open `http://127.0.0.1:3000`. Try a guest workspace or [create an account with email and password](/docs/authentication/email-password.md). Studio shows social buttons as soon as you configure a provider and restart the server.

> **Deployment** For an existing deployment, run the new binary's `migrate` command before serving requests. Development applies local SQLite migrations automatically. For [remote identities](/docs/orm.md#unified-storage), run `zidren db migrate` before starting the server.

To try the account settings separately, run `zidren dev` in `examples/auth` from the framework checkout. Open [localhost:3007](http://localhost:3007/), register and request an email verification code. In another terminal, run `zidren mail examples/auth` from the checkout root to read the local message.

## Two-factor authentication

Password accounts can [pair an authenticator and generate recovery codes](/docs/authentication/two-factor.md). Read `auth.session.two_factor_enabled` inside the signed-in branch. Include a `code` field in the login form before offering enrollment.

## Passkeys

Use [passkeys](/docs/authentication/passkeys.md) to sign in with a device or security key. Zidren handles the browser prompt and verifies the response on the server. Existing 2FA requirements still apply.

## Organizations and teams

Use [organizations and teams](/docs/authentication/organizations.md) to switch workspaces, invite members by email and manage roles. Protect custom writes with `ctx.with_organization` so a stale form cannot write to a different organization.

## Social sign-in

Choose a provider for setup instructions, callback URLs and code examples. The order in `ZIDREN_AUTH_PROVIDERS` controls the order of the buttons.

| Provider | ID | Identity requirement |
| --- | --- | --- |
| [Discord](/docs/authentication/discord.md) | `discord` | Verified Discord email |
| [Dropbox](/docs/authentication/dropbox.md) | `dropbox` | Verified account email |
| [GitHub](/docs/authentication/github.md) | `github` | Verified primary email |
| [GitLab](/docs/authentication/gitlab.md) | `gitlab` | Public, verified email on GitLab.com |
| [Google](/docs/authentication/google.md) | `google` | Verified Google account email |
| [LinkedIn](/docs/authentication/linkedin.md) | `linkedin` | Email and verification claims |
| [Slack](/docs/authentication/slack.md) | `slack` | Verified email from Sign in with Slack |
| [Custom OIDC](/docs/authentication/oidc.md) | `oidc:work` | Compatible issuer and UserInfo claims |

For multiple providers, combine their IDs and supply both credentials for each one. The example below assumes you already set the variables in the GitHub and Google guides.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000" \
ZIDREN_AUTH_PROVIDERS="github,google" \
zidren dev
```

A missing credential stops startup. Remove an ID and restart the server to disable its routes. Credentials alone do not enable a provider. Set variables in the process environment or your deployment's secret manager. For local development, see [environment files](/docs/configuration.md#environment-variables).

## Built-in client

Place this in `app/routes/page.zidren`. Run `zidren dev` to start the application. The compiler detects `auth` and includes the backend automatically. If this is the first use of authentication in a running frontend-only project, restart the dev server.

```zidren
{#if auth.signed_in}
  <p>Signed in as {auth.session.user.email}</p>
  <form action={auth.sign_out}><button>Sign out</button></form>
{:else}
  <form action={auth.sign_in_email}>
    <label>Email <input type="email" name="email" autocomplete="username" required /></label>
    <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
    <button>Sign in</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

This form signs in an existing user. To create accounts, see [email registration](/docs/authentication/email-password.md#sign-up). The built-in actions work without a separate handler. Use a [custom action](/docs/handlers.md) for additional business rules.

## Render sign-in buttons

Each item in `auth.providers` contains only `id`, `name` and `url`. Keep `data-reload` so the browser follows the provider redirect. Studio already includes provider buttons.

```zidren
{#each auth.providers as provider}
  <a href={provider.url} data-reload>
    Continue with {provider.name}
  </a>
{/each}
```

## Read the session

**Client**

```zidren
{#if auth.signed_in}
  <p>{auth.session.user.email}</p>
{/if}
```

**Server**

```rust
let session = ctx.auth().get_session()?;
```

Read `auth.session` inside the signed-in branch. A session has `user.id`, `user.email`, `email_verified`, `guest` and `has_password`. The server returns `None` for anonymous visitors. The page receives fresh session data after an action or navigation. [Protect private data on the server](/docs/sessions.md#protect-a-page) even if the UI hides it.

## Optional JSON endpoints

The built-in client and Rust handlers work with these endpoints disabled. Set `ZIDREN_AUTH_API` on the server only if you need JSON routes.

| Value | Available operations |
| --- | --- |
| Unset | JSON auth endpoints disabled |
| `session` | Read the session, list providers and sign out |
| `email` | Also allow email sign-in |
| `email,register` | Also allow public email registration |

JSON operations use the built-in rules directly. Keep public registration disabled if you require an invitation.

## Security and deployment

- Social sign-in can create new accounts. Zidren checks the provider subject and verified email. It never merges two accounts just because their emails match.
- A sign-in attempt expires after ten minutes. Starting another attempt replaces the pending one. Zidren sends a PKCE S256 challenge, exchanges the authorization code on the server and reads the provider profile. It does not accept ID tokens submitted by the client.
- In production, set `ZIDREN_HTTPS=1` and use your public HTTPS origin for `ZIDREN_AUTH_URL`. Preserve the public Host header through a trusted proxy. Restrict direct access to the application port.
- Keep secrets out of templates and logs. Redact callback query strings, cookies, CSRF headers and request bodies. Apply request limits at the edge and test the registered callback before launch.

# Email & Password

Use the Client examples directly in `page.zidren`. Zidren handles POST, the CSRF token and session updates. The Server examples show the equivalent calls inside a custom Rust action.

> **Public registration** A form using `auth.sign_up_email` enables registration on every route that includes it, even inside a conditional or shared component. For invitation-only signup, use a custom action that checks the invitation before creating the account.

## Sign up

Registration creates an account and signs it in immediately. Start from an anonymous session.

**POST** Current page

**Client**

```zidren
<form action={auth.sign_up_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="new-password" required /></label>
  <button>Create account</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_up_email(&email, &password)?;
let session = ctx.auth().get_session()?;
```

| Parameter | Rust type | Requirement |
| --- | --- | --- |
| `email` | `&str` | Required. A valid, unique email address |
| `password` | `&str` | Required. At least 12 characters and at most 512 bytes |

The server trims and lowercases the email and hashes passwords with Argon2id. Registration and login share a limit of eight attempts per email in five minutes.

## Sign in

Pass the email and password from the form. For accounts with [two-factor authentication](/docs/authentication/two-factor.md#sign-in-with-a-code), include the `code` field too. Keep credentials out of URLs and logs.

**POST** Current page

**Client**

```zidren
<form action={auth.sign_in_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_in_email(&email, &password)?;
let session = ctx.auth().get_session()?;
```

After sign-in, `auth.signed_in` becomes true. Validation messages appear in `form.error`. Use the same error text for an unknown account and an incorrect password.

## Sign out

**POST** Current page

**Client**

```zidren
<form action={auth.sign_out}>
  <button>Sign out</button>
</form>
```

**Server**

```rust
ctx.auth_mut().sign_out()?;
```

Sign-out rotates the session cookie. The page sees `auth.signed_in` become false and the [server session](/docs/authentication.md#read-the-session) becomes `None`. Signing out of a guest workspace also deletes its temporary records.

## Change password

Offer this form to signed-in users who have a password. Guest and social-only accounts have `auth.session.has_password` set to false. Users who forgot their password can [request a reset code](/docs/sessions.md#reset-a-forgotten-password).

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.has_password}
    <form action={auth.change_password}>
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      <label>New password
        <input type="password" name="new_password" autocomplete="new-password" minlength="12" required />
      </label>
      <button>Change password</button>
    </form>
    {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
    {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {/if}
{/if}
```

**Server**

```rust
ctx.auth_mut().change_password(&current_password, &new_password)?;
```

Zidren checks the current password and requires a different password of at least 12 characters and at most 512 bytes. To check a second entry in the built-in form, include an optional `confirmation` field. On success, the browser receives a fresh session cookie and CSRF token. All other sessions and outstanding verification and reset codes for this account are revoked. This action works without email delivery.

## Customize the server action

For a custom redirect, replace the built-in action with a named action. Place this in `page.zidren`.

```zidren
<form action={actions.login}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

Handle the submission in the adjacent `server.rs`.

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, json};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

pub fn load(_ctx: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "login" {
        return Err(Error::NotFound);
    }
    let input: Credentials = form.parse()?;
    ctx.auth_mut().sign_in_email(&input.email, &input.password)?;
    ctx.redirect("/")
}
```

## Email verification and recovery

Registration does not verify the email. Use [verification and reset codes](/docs/sessions.md#email-and-recovery) for password accounts, and [configure SMTP](/docs/sessions.md#production-mail) before enabling production mail. Resetting the password revokes all sessions and [passkeys](/docs/authentication/passkeys.md) for that account. Two-factor authentication stays enabled.

# Two-factor authentication

Add a time-based code to email and password sign-in. A user can pair an authenticator app by scanning a QR code or entering a setup key. Each account also gets eight single-use recovery codes. Guest and social-only accounts cannot enroll.

## Try it locally

Run `zidren dev` in `examples/auth`. Register a password account, open **Two-factor authentication** and enter your password. Scan the QR code in your authenticator app. Confirm with a six-digit code and save the recovery codes somewhere private.

Sign out and wait for the authenticator to display a new code. Enter your email, password and the new code together. A code used for setup cannot be used again.

## Configure the server

On loopback with local SQLite identities, `zidren dev` creates a private development key in `.zidren/2fa.key` when a template declares `auth.begin_two_factor` and no key is configured. Restart the dev server after first adding the setup form. Keep this file and the database together across restarts and out of version control.

For production or [remote identities](/docs/orm.md#unified-storage), generate 32 random bytes once. Store them as 64 lowercase hexadecimal characters in your secret manager. Set `ZIDREN_2FA_KEY` to that value on every instance. Configure HTTPS and run the new binary's `migrate` command before serving requests.

> **Keep the key stable** Back up the key separately from the database. Changing or losing it can prevent sign-in. Startup checks the key against an existing enrollment when available. Without a key, a new production installation leaves setup disabled.

## Sign in with a code

Update the login form before allowing enrollment. The optional `code` field accepts an authenticator code or an unused recovery code. A password alone cannot start a session once the account has enrolled.

**Client**

```zidren
<form action={auth.sign_in_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  {#if auth.two_factor_available}
    <label>Authenticator or recovery code
      <input name="code" autocomplete="one-time-code" spellcheck="false" />
    </label>
  {/if}
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_in_email_with_code(&email, &password, &code)?;
```

Pass an empty string when the user leaves the field blank. The optional JSON endpoint `POST /_zidren/auth/sign-in/email` accepts the same three fields. Failed checks count toward the sign-in attempt limit. Password resets leave the second factor enabled.

## Pair an authenticator

Put both setup forms and the recovery code list on the same account page. The first action checks the current password and starts a ten-minute setup bound to this session. The second verifies an authenticator code before activation. Zidren generates the QR path on the server. Keep analytics, third-party scripts and session recording off this page.

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.has_password && auth.two_factor_available}
    {#if auth.session.two_factor_enabled}
      <p>Two-factor authentication is on.</p>
      {#each auth.recovery_codes as code}
        <p><code>{code}</code></p>
      {/each}
    {:else}
      {#if auth.two_factor_setup.pending}
        <svg width="256" height="256" viewBox={auth.two_factor_setup.view_box} style="background:white">
          <path fill="black" d={auth.two_factor_setup.qr_path} />
        </svg>
        <p>Manual key <code>{auth.two_factor_setup.secret}</code></p>
        <form action={auth.confirm_two_factor}>
          <label>Code <input name="code" inputmode="numeric" autocomplete="one-time-code" required /></label>
          <button>Turn on 2FA</button>
        </form>
      {:else}
        <form action={auth.begin_two_factor}>
          <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
          <button>Set up authenticator</button>
        </form>
      {/if}
    {/if}
  {/if}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the first action
ctx.auth_mut().begin_two_factor(&current_password)?;

// In the account loader
let setup = ctx.auth().two_factor_setup()?;

// In the confirmation action
let recovery_codes = ctx.auth_mut().confirm_two_factor(&code)?;
```

The built-in form returns the codes only in the successful POST response. In custom Rust handlers, return the codes to the user once in a private response. Never put them in a URL, log or success notice.

## Replace codes or disable 2FA

Both actions require the current password and a fresh authenticator code or unused recovery code. Show these forms only to enrolled users. Put the replacement form on the page that renders `auth.recovery_codes`.

**Client**

```zidren
<form action={auth.regenerate_recovery_codes}>
  <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
  <label>Code <input name="code" autocomplete="one-time-code" required /></label>
  <button>Replace recovery codes</button>
</form>
{#each auth.recovery_codes as code}
  <p><code>{code}</code></p>
{/each}
<form action={auth.disable_two_factor}>
  <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
  <label>Code <input name="code" autocomplete="one-time-code" required /></label>
  <button>Turn off 2FA</button>
</form>
```

**Server**

```rust
// In the replacement action
let codes = ctx.auth_mut().regenerate_recovery_codes(&current_password, &code)?;

// In the disable action
ctx.auth_mut().disable_two_factor(&current_password, &code)?;
```

Replacing codes invalidates the previous set. Enabling or disabling 2FA and replacing recovery codes all rotate the current session, end other sessions and invalidate outstanding email codes. There is no email-only bypass if the user loses both the authenticator and all recovery codes.

# Passkeys

Let users sign in with their device's screen lock or a compatible security key. Zidren requests a discoverable WebAuthn credential with user verification. The browser asks the user to choose a key, so the sign-in form can skip both email and password. If the account uses [two-factor authentication](/docs/authentication/two-factor.md), the user still needs a fresh authenticator code or an unused recovery code.

## Try it locally

Run `zidren dev` in `examples/auth` and open `http://localhost:3007` using the port shown by your server. Use the same hostname throughout. The numerical loopback address does not enable passkeys.

1. Create a password account. Select **Manage passkeys** and give the key a name.
2. Enter the current password and, if enabled, your second factor. Choose **Add passkey** and follow the device prompt.
3. Sign out. Select **Continue with a passkey** and choose the credential you just created. If your account has 2FA, expand the code field first.

Use a hybrid or client page in a browser with WebAuthn JSON support. The Zidren runtime calls the browser credential API for you. Keep password sign-in available for unsupported browsers and devices.

## Test on a phone

Open the app on a hostname that the phone can resolve, with an HTTPS certificate the phone trusts. Set `ZIDREN_PASSKEY_ORIGIN` to that exact origin. A local IP address can serve the page, but WebAuthn requires a domain. On a phone, `localhost` points to the phone itself unless you forward the development port over USB.

Sign in with your password on the test domain and add a passkey there. A key registered on `localhost` belongs to that relying party and cannot sign you in on a different domain.

## Configure the server

Development on loopback uses `http://localhost:<port>` by default. In production, set the exact public origin and run the new binary's `migrate` command before serving requests.

```sh
ZIDREN_HTTPS=1
ZIDREN_PASSKEY_ORIGIN=https://accounts.example.com
```

Terminate HTTPS at your trusted proxy and preserve the public Host header. Include any nonstandard port. Omit paths, queries and fragments. The hostname becomes the relying party ID. Keep it stable across deployments. Production leaves enrollment and passkey sign-in disabled when the origin is unset.

## Sign in

Place this form alongside your existing email sign-in. The code field is optional for users without 2FA. Use a text input so it also accepts recovery codes.

**Client**

```zidren
{#if !auth.signed_in && auth.passkeys_available}
  <form action={auth.sign_in_passkey}>
    {#if auth.two_factor_available}
      <label>2FA code if enabled
        <input name="code" autocomplete="one-time-code" />
      </label>
    {/if}
    <button>Continue with a passkey</button>
  </form>
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// First request. Send the public options to the browser.
let options = ctx.auth_mut().begin_passkey_sign_in()?;

// Second request. Verify the browser credential and optional 2FA code.
ctx.auth_mut().finish_passkey_sign_in(&credential, &code)?;
```

## Add a passkey

Only signed-in password accounts can enroll. Choose a name up to 64 characters long. Each account can register up to ten keys. Zidren checks the password and any required second factor before the device prompt. A recovery code is consumed at this step even if the user later cancels.

**Client**

```zidren
{#if auth.signed_in && auth.passkeys_available}
  {#if auth.session.has_password}
    <form action={auth.register_passkey}>
      <label>Passkey name <input name="name" maxlength="64" required /></label>
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Add passkey</button>
    </form>
  {/if}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// First request. Use an empty code for accounts without 2FA.
let options = ctx.auth_mut().begin_passkey_registration(&password, &name, &code)?;

// Second request. Store the verified public credential.
ctx.auth_mut().finish_passkey_registration(&credential)?;
```

The built-in forms handle both requests. For custom Rust handlers, return the public options from the first request. Pass the browser credential as a JSON string on the second request. Keep both requests on the same origin and session with CSRF protection. A challenge expires in two minutes, is single-use and replaces the previous challenge for that session.

## List and remove keys

Use the public record ID to remove one passkey. The user can also delete the saved entry from their device or password manager.

**Client**

```zidren
{#if auth.signed_in}
  {#each auth.passkeys as key (key.id)}
    <p>{key.name} · Added {key.created_at} UTC</p>
    <form action={auth.remove_passkey}>
      <input type="hidden" name="id" value={key.id} />
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Remove passkey</button>
    </form>
  {/each}
{/if}
```

**Server**

```rust
let keys = ctx.auth().list_passkeys()?;
ctx.auth_mut().remove_passkey(&id, &password, &code)?;
```

Adding or removing a passkey rotates the current session, ends other sessions and invalidates outstanding email codes. Changing a known password keeps the keys. [Resetting a forgotten password](/docs/sessions.md#reset-a-forgotten-password) revokes all passkeys and sessions while keeping 2FA enabled.

## Troubleshooting

- **The button is missing.** The sign-in example shows it only when signed out and `auth.passkeys_available` is true. Check the hostname, scheme and port against the configured origin. For local development, open `localhost` instead of `127.0.0.1`.
- **Passkey request cancelled or unavailable.** The browser could not complete the device prompt. Check that the device has a screen lock and that the browser can use a passkey provider. A working fingerprint reader alone does not guarantee browser support. Try a compatible security key or sign in with your password.
- **Could not verify this passkey.** Start again in the same tab. Challenges expire after two minutes. Starting another request in the same session replaces the first challenge.

# Organizations and teams

One account can belong to several organizations. Each session has its own active organization. Teams group people inside an organization and grant no additional permissions.

## Try it locally

1. Run `zidren dev` in `examples/auth`. Open the URL printed by the server, register and request a verification code. Run `zidren mail examples/auth` from the repository root and enter the code to verify your email.
2. Open **Organizations** and choose **Create organization**. Under **Teams**, create a team. Open **Members**, enter a second address and select the team before sending the invitation. Read the invitation code with the same command.
3. In a private browser window, register with the invited address. Verify the address, then open **Invitation inbox** and choose **Accept invitation**. You can also use **Join with a code** under **Organizations**.
4. Back in the first window, open **Teams** to see the new member on the roster.

Development applies local SQLite migrations automatically. For [remote identities](/docs/orm.md#unified-storage), run `zidren db migrate` before starting the server. In production, run the new binary's `migrate` command and configure [SMTP delivery](/docs/sessions.md#production-mail). Existing invitations remain organization-only after migration. The local mail preview is available only in development on loopback.

## Create and switch

A signed-in, permanent account can create an organization. The creator becomes its owner. Creating, joining or switching selects the organization for this session and clears page drafts on enhanced form submissions. Separate logins can select different organizations. Tabs sharing one cookie share the selection.

**Client**

```zidren
{#if auth.signed_in && !auth.session.guest}
  <form action={auth.create_organization}>
    <label>Organization name <input name="name" maxlength="80" required /></label>
    <button>Create organization</button>
  </form>
  {#each auth.organizations as org (org.id)}
    {#if org.active}
      <strong>{org.name} ({org.role})</strong>
    {:else}
      <form action={auth.switch_organization}>
        <input type="hidden" name="organization_id" value={org.id} />
        <button>Switch to {org.name}</button>
      </form>
    {/if}
  {/each}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the create action
let id = ctx.auth_mut().create_organization(&name)?;
// In the switch action
ctx.auth_mut().switch_organization(&organization_id)?;
```

Read `ctx.auth().list_organizations()?` for the switcher and `ctx.auth().active_organization()?` for the current selection. A new session starts with no selection. In templates, guard `auth.organization` with `auth.has_organization`.

## Invite a member

Owners and admins with verified email addresses can send invitations. The recipient signs in with the invited address and has 15 minutes to accept through the invitation inbox or with the single-use email code. Joining grants the member role. A new invitation to the same address in the same organization replaces the previous code. Revoking the invitation, removing the sender or demoting them to member also invalidates it.

To add a new member to a team on acceptance, include the optional `team_id` in `auth.invite_member`. Leave it empty or omit it for an organization-only invitation. Sending another invitation replaces the code and the team selection. The team must belong to the active organization.

In **Members**, open **Pending invitations** and choose **Resend invitation** to keep the same email address and team. Send only `organization_id` and `invitation_id`. Zidren looks up the recipient and team in the active organization and records the verified owner or admin who resends as the new sender.

Once the local inbox or mail queue accepts the message, the new ID and code replace the old ones and expire in 15 minutes. A queue error leaves the original invitation intact. A later SMTP delivery failure does not restore the old code. Sends and resends share a limit of eight attempts per sender every five minutes.

Only pending invitations can be resent. If the invitation expired, was revoked, declined or replaced, refresh the list before sending a new invitation. If the recipient already joined, manage their access under **Members**.

**Client**

```zidren
{#if auth.has_organization && auth.organization.role != "member"}
  {#if auth.mail_enabled && auth.session.email_verified}
    <form action={auth.invite_member}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <label>Email <input type="email" name="email" required /></label>
      <label>Team (optional)
        <select name="team_id">
          <option value="">Organization only</option>
          {#each auth.organization.teams as team}
            <option value={team.id}>{team.name}</option>
          {/each}
        </select>
      </label>
      <button>Invite member</button>
    </form>
    {#each auth.organization.invitations as invite (invite.id)}
      <form action={auth.resend_invitation}>
        <input type="hidden" name="organization_id" value={auth.organization.id} />
        <input type="hidden" name="invitation_id" value={invite.id} />
        <button>Resend invitation to {invite.email}</button>
      </form>
    {/each}
  {/if}
{/if}
{#if auth.signed_in && !auth.session.guest}
  <form action={auth.accept_invitation}>
    <label>Invitation code <input name="code" autocomplete="one-time-code" required /></label>
    <button>Join organization</button>
  </form>
{/if}
```

**Server**

```rust
// In the sender's action
if team_id.is_empty() {
    ctx.auth_mut().invite_member(&organization_id, &email)?;
} else {
    ctx.auth_mut().invite_to_team(&organization_id, &team_id, &email)?;
}
// In a separate resend action
ctx.auth_mut().resend_invitation(&organization_id, &invitation_id)?;
// In the recipient's action
let joined_id = ctx.auth_mut().accept_invitation(&code)?;
```

## Invitation inbox

In Accounts, open **Invitation inbox** from your account page. A verified recipient can accept or decline an invitation without copying a code. The inbox works even before the recipient joins an organization. If the address is unverified, use **Organizations** and **Join with a code** or verify the address first.

Use `auth.pending_invitations` for invitations sent to the signed-in user. Use `auth.organization.invitations` for invitations sent by the active organization. Zidren loads the personal inbox only on routes that reference it. Signed-out users, guests and accounts without a verified address get an empty list.

**Client**

```zidren
{#each auth.pending_invitations as invite (invite.id)}
  <article>
    <h2>{invite.organization_name}</h2>
    {#if invite.team_name != ""}<p>Team &middot; {invite.team_name}</p>{/if}
    <p>Invited by {invite.sender_email}. Expires {invite.expires_at} UTC.</p>
    <form action={auth.accept_pending_invitation}>
      <input type="hidden" name="invitation_id" value={invite.id} />
      <button>Accept invitation</button>
    </form>
    <form action={auth.decline_invitation}>
      <input type="hidden" name="invitation_id" value={invite.id} />
      <button>Decline</button>
    </form>
  </article>
{/each}
```

**Server**

```rust
// In a loader
let invitations = ctx.auth().pending_invitations()?;
// In the accept action
let joined_id = ctx.auth_mut().accept_pending_invitation(&invitation_id)?;
// In the decline action
ctx.auth_mut().decline_invitation(&invitation_id)?;
```

Both actions take only `invitation_id`. The server checks the live session, verified recipient, expiry and sender's current permissions before consuming the invitation. Either response also invalidates the email code. Accepting grants the member role and selects that organization for the session. Declining preserves the current selection and records the recipient's email in the organization's audit log.

Both invitation lists expose `team_name`, an empty string for organization-only invitations. Whether the recipient accepts from the inbox or uses a code, the server takes the team from the stored invitation. It creates both memberships and writes the `member.joined` and `team.member_added` audit events in one transaction. If a step fails, the invitation remains usable until it expires.

## Manage teams

Use **Add to team** for existing members. To invite someone new, choose the team under **Members**. Team names must be unique within the organization. Removing a member from the organization also clears their team memberships and active selections there.

**Client**

```zidren
{#if auth.has_organization}
  {#each auth.organization.teams as team (team.id)}
    <h3>{team.name}</h3>
    {#each team.members as person (person.id)}
      <p>{person.email}</p>
    {/each}
  {/each}
  {#if auth.organization.role != "member"}
    <form action={auth.create_team}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <label>Team name <input name="name" maxlength="80" required /></label>
      <button>Create team</button>
    </form>
  {/if}
{/if}
```

**Server**

```rust
let team_id = ctx.auth_mut().create_team(&organization_id, &name)?;
ctx.auth_mut().add_team_member(&organization_id, &team_id, member_id)?;
```

## Rename an organization or team

Owners can edit the organization name under **Settings**. Owners and admins can open **Teams**, expand **Rename team** and save a new name. IDs, roles, team rosters and active selections stay the same.

Zidren trims the name and accepts 1 to 80 characters without control characters. Team names must remain unique within the organization. Saving the current name leaves the audit log unchanged. A change records the old and new names in the same transaction.

Invitation and ownership emails identify the organization by name. Before renaming an organization, finish or cancel any ownership transfer and resolve pending invitations. Before renaming a team, resolve invitations for that team. You can revoke invitations under **Members** or wait for them to expire.

**Client**

```zidren
{#if auth.has_organization && auth.organization.role == "owner"}
  <form action={auth.rename_organization}>
    <input type="hidden" name="organization_id" value={auth.organization.id} />
    <label>Display name <input name="name" value={auth.organization.name} maxlength="80" required /></label>
    <button>Save name</button>
  </form>
{/if}
```

For `auth.rename_team`, also submit `team_id` and set the input value to the team's current name.

**Server**

```rust
// In the organization settings action
ctx.auth_mut().rename_organization(&organization_id, &name)?;
// In the team settings action
ctx.auth_mut().rename_team(&organization_id, &team_id, &name)?;
```

## Roles and actions

In Accounts, use **Members** to search by email. Owners and admins can search pending invitations in the same field. The filter survives in-place actions such as resending an invitation and resets when you switch organizations.

All members can read the directory, including member emails and team rosters. Only owners and admins see pending invitations. A route using `auth.organization` loads the entire active directory, even if it displays just the name. Use `auth.organizations` for a lightweight switcher. Rust handlers can read the full directory with `ctx.auth().organization_directory()?`.

Each action below also requires `organization_id`. Call the matching method on `ctx.auth_mut()` with the organization ID first. Use `zidren_actions::organizations::Role` for roles in Rust.

| Form action | Additional fields | Who can use it |
| --- | --- | --- |
| `auth.rename_organization` | `name` | Owner |
| `auth.rename_team` | `team_id`, `name` | Owner or admin |
| `auth.resend_invitation` | `invitation_id` | Owner or admin with a verified email and mail enabled |
| `auth.revoke_invitation` | `invitation_id` | Owner or admin |
| `auth.change_member_role` | `member_id`, `role` | Owner can assign `admin` or `member` |
| `auth.remove_member` | `member_id` | Owner can remove admins or members. Admins can remove members |
| `auth.leave_organization` | None | Admin or member |
| `auth.add_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.remove_team_member` | `team_id`, `member_id` | Owner or admin |
| `auth.delete_team` | `team_id` | Owner or admin |

An owner must transfer ownership before leaving the organization. Deleting a team cancels its pending invitations and leaves existing organization memberships intact.

## Transfer ownership

Both accounts need verified email addresses. In the Accounts demo, sign in with each account in a separate browser profile. Open **Organizations** and select the same organization in each profile.

1. As owner, open **Members**. If the recipient needs admin access, expand **Manage** beside their email and choose **Make admin**. Open **Settings**, expand **Choose a new owner**, select their email and choose **Email me a transfer code**.
2. Check the recipient and organization in the message sent to the owner. During local development, run `zidren mail examples/auth` from the framework directory. Enter the code in the session that requested it. Select **Confirm transfer offer** and keep that session signed in.
3. As the chosen admin, open **Settings** or follow **Review your ownership offer** from **Overview**. Choose **Accept ownership** or **Decline transfer**. The admin does not need the owner's email code.

The entire flow expires 15 minutes after the request. Confirmation and acceptance each require that account's own authenticator or recovery code when 2FA is enabled. The owner can cancel until acceptance. Removing or demoting the recipient, ending the initiating session or letting it expire invalidates the transfer.

> **After acceptance** The administrator becomes the only owner. The previous owner becomes an admin and can be removed by the new owner. Other memberships and team assignments stay unchanged.

Read `auth.organization.transfer` inside the active organization branch. Its `status` is an empty string when no transfer is visible, `confirm` for the owner awaiting email confirmation, or `offered` for the owner and selected admin. The object also contains `id`, `owner_email`, `recipient_email` and `expires_at` (UTC). The transfer ID identifies the offer and is separate from the private email code.

**Client**

```zidren
{#if auth.has_organization && auth.organization.role == "admin"}
  {#if auth.organization.transfer.status == "offered"}
    <form action={auth.accept_ownership_transfer}>
      <input type="hidden" name="organization_id" value={auth.organization.id} />
      <input type="hidden" name="transfer_id" value={auth.organization.transfer.id} />
      <p>Become the owner of {auth.organization.name}?</p>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="factor_code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Accept ownership</button>
    </form>
  {/if}
{/if}
```

**Server**

```rust
use zidren_actions::{Context, Result};

pub fn accept(ctx: &mut Context, org: &str, transfer: &str, factor_code: &str) -> Result<()> {
    ctx.auth_mut().accept_ownership_transfer(org, transfer, factor_code)
}
```

Every action requires `organization_id`. Rust methods on `ctx.auth_mut()` take the organization ID first, followed by the fields below in order. Pass an empty string for `factor_code` when 2FA is off. In Rust, read the current transfer through `ctx.auth().organization_directory()?` and the directory's `transfer` field.

| Form action | Additional fields | Caller |
| --- | --- | --- |
| `auth.request_ownership_transfer` | `member_id` | Owner |
| `auth.confirm_ownership_transfer` | `transfer_id`, `code`, `factor_code` | Owner in the initiating session |
| `auth.cancel_ownership_transfer` | `transfer_id` | Owner |
| `auth.accept_ownership_transfer` | `transfer_id`, `factor_code` | Selected admin |
| `auth.decline_ownership_transfer` | `transfer_id` | Selected admin |

## Audit log

Open **Organizations**, select an organization you own or administer and choose **Audit log**. Create a team or invite someone to see the new event. Search by actor email or event target, such as a team name. The search combines with the category buttons and covers the latest 100 events.

Use `auth.organization_audit_log` on a dedicated page. Zidren loads the log only for routes that reference this field, including through a component or layout. The server checks the current session, selected organization and role together. Members, signed-out visitors and sessions without a selection receive an empty list. A role change takes effect on the next request.

**Client**

```zidren
{#each auth.organization_audit_log as event (event.id)}
  <article>
    <strong>{event.action}</strong>
    <p>{event.target}</p>
    <small>By {event.actor} · {event.created_at} UTC</small>
  </article>
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let events = ctx.auth().organization_audit_log()?;
    Ok(json!({ "events": events }))
}
```

Each `AuditEvent` has an organization-local `id`, a UTC timestamp (`created_at`), the actor's email, a display target, an action and a category. Events appear newest first.

| Category | Actions |
| --- | --- |
| `organization` | `organization.created`, `organization.renamed`, `ownership.requested`, `ownership.offered`, `ownership.cancelled`, `ownership.declined`, `ownership.transferred` |
| `people` | `member.invited`, `invitation.resent`, `invitation.revoked`, `invitation.declined`, `member.joined`, `member.role_changed`, `member.removed`, `member.left` |
| `teams` | `team.created`, `team.renamed`, `team.member_added`, `team.member_removed`, `team.deleted` |

An invitation entry means the local inbox or mail queue accepted the message. SMTP delivery can still fail. The log covers built-in organization changes only. Switching organizations, signing in and custom application writes do not create events.

> **Storage** The 100-event limit applies to reads. The identity store keeps earlier rows, including historical email addresses and team names, until you remove them or delete the organization. Plan retention for this data. Run the new binary's `migrate` command before serving an existing production database. Earlier actions are not backfilled.

## Protect application data

Include the organization ID shown when the form was rendered. In your own Rust action, pass it to `ctx.with_organization` along with the minimum role. Zidren checks the live session, current selection and membership in the same transaction as the closure. A form from a tab showing a previous organization fails the check. Returning an error rolls back the transaction.

```rust
use zidren_actions::{Context, Result, organizations::Role};

pub fn add_project(ctx: &mut Context, expected_id: &str, name: &str) -> Result<()> {
    ctx.with_organization(expected_id, Role::Admin, |tx, org| {
        tx.execute(
            "INSERT INTO projects (organization_id, name) VALUES (?1, ?2)",
            [org.id.as_str(), name],
        )?;
        Ok(())
    })
}
```

Create the `projects` table in an application migration. Filter reads, updates and deletes by the authorized organization ID too. The transaction covers the configured [identity store](/docs/orm.md#unified-storage). Closures now receive `&zidren_actions::identity::Transaction<'_>`. If you annotated a SQLite transaction explicitly, remove that annotation and use the inferred type. Use static SQL with numbered parameters (`?1`, `?2`) and portable integer, text or binary values. Keep SQL simple. The remote adapter supports the framework's statement subset and does not translate arbitrary SQLite syntax. Queries through a separate ORM connection need their own tenant filters and transaction handling.

# Sessions and recovery

## Start with Studio

```sh
zidren new dashboard --template studio
cd dashboard
zidren dev
```

Studio reads the session with `ctx.auth().get_session()?`. See [authentication](/docs/authentication.md) to enable social providers or [email and password](/docs/authentication/email-password.md) for registration. Scope every private query to the current identity. Check `ctx.is_guest()?` to identify a guest. Signing out of a guest workspace deletes the guest user and dependent records with cascading foreign keys. A new guest sign-in also removes expired guest accounts.

Passwords use Argon2id. Session tokens rotate at sign-in and sign-out. Login and registration share an eight-attempt limit per email address per five minutes. Password reset applies only to accounts with a password.

## Protect a page

Use this loader in a private page's `server.rs`. The user must have a session and a verified address. Check the same conditions in each action that changes protected data.

```rust
use zidren_actions::{Context, Data, Error, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let user = ctx.require_user()?;
    if ctx.is_guest()? || !ctx.email_verified()? {
        return Err(Error::Forbidden);
    }
    Ok(json!({"email": user.email}))
}
```

In the adjacent template, read `{data.email}`. A guest also has an identity, so `require_user()` alone accepts guest sessions. Use [Context](/docs/context.md) for the full list of account methods.

## Registration and sign-in

Registration signs the new account in immediately. Passwords must contain at least 12 characters and at most 512 bytes. Studio lets users work with tasks before verifying their address. Guest mode is available through **Try the live demo** without a password.

Session cookies use HttpOnly and SameSite=Lax. Anonymous sessions last one hour and authenticated sessions last seven days. [Configure HTTPS](/docs/configuration.md#environment-variables) behind a trusted proxy. Use separate browser profiles to verify that two accounts see only their own records.

## Manage active sessions

Place the following in a page such as `app/routes/sessions/page.zidren`. Open the same account in two separate browser profiles, then visit the page to see both sign-ins. Tabs sharing one cookie count as a single session.

**Client**

```zidren
{#if auth.signed_in}
  {#each auth.sessions as session (session.id)}
    <article>
      <strong>{session.device}</strong>
      <small>Signed in {session.signed_in_at} UTC</small>
      {#if session.current}
        <span>This session</span>
      {:else}
        <form action={auth.revoke_session}>
          <input type="hidden" name="id" value={session.id} />
          <button>End session</button>
        </form>
      {/if}
    </article>
  {/each}
  <form action={auth.revoke_other_sessions}>
    <button>End all other sessions</button>
  </form>
  {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

**Server**

```rust
// In a loader
let sessions = ctx.auth().list_sessions()?;

// In a single-session action, read id from the form
ctx.auth_mut().revoke_session(&id)?;

// In a separate action, keep only the current session
let revoked = ctx.auth_mut().revoke_other_sessions()?;
```

The current session comes first. Each entry has a public `id`, a `current` flag, a `device` label and UTC timestamps `signed_in_at` and `expires_at`. Device labels come from browser hints and can be inaccurate. Use them only for display. Signed-out visitors get an empty list.

Both actions keep the current session. Use `auth.sign_out` to end it. An expired, unknown, current or unrelated target returns the same validation error. A revoked session loses access on its next request. Already rendered pages may still show their previous content.

Run the new executable's `migrate` command before serving an existing production database. Sessions created before migration appear as **Unknown device**. Development applies local SQLite migrations automatically. For [remote identities](/docs/orm.md#unified-storage), run `zidren db migrate` before starting the server.

## Email and recovery

In Studio, create an account, choose **Verify email** and request a code. In another terminal, run `zidren mail examples/studio` from the framework repository root. Inside an app or its subdirectories, `zidren mail` uses the nearest `zidren.toml`. Copy the last code for your address and operation into the form. To try password recovery, sign out and choose **Forgot password?**.

Local development on loopback writes test messages under the app's `.zidren/mail/`. These files contain plaintext codes. Keep the directory private and out of version control. The CLI shows the last 15 minutes. A subsequent delivery removes expired previews.

The [account handler](https://github.com/zidren-lab/zidren/tree/main/examples/studio/app/routes/account/server.rs) uses `ctx.request_verification()` and `ctx.verify_email(code)` for a signed-in account. Call `ctx.email_verified()?` in any handler that requires verification. Studio allows unverified users to manage their own tasks.

Use `ctx.request_password_reset(email)` and `ctx.reset_password(code, password)` for recovery. Studio returns the same confirmation for registered and unknown addresses. Codes expire in 15 minutes. Issuing another code for the same purpose replaces the first. Resetting the password revokes all sessions, [passkeys](/docs/authentication/passkeys.md) and outstanding email codes for the account. Two-factor authentication stays enabled. Use `ctx.success(message)` to show `{form.success}` after a successful action.

## Verify an email address

In a signed-in account page, send a code to the current user's email address. After verification, the page receives the updated `auth.session.email_verified` value. Only use session fields inside the signed-in branch.

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.email_verified}
    <p>Email verified</p>
  {:else}
    {#if auth.mail_enabled && !auth.session.guest}
      <form action={auth.request_verification}>
        <button>Send verification code</button>
      </form>
      <form action={auth.verify_email}>
        <label>Verification code <input name="code" autocomplete="one-time-code" required /></label>
        <button>Verify email</button>
      </form>
    {/if}
  {/if}
{/if}
{#if form.success != ""}<p role="status">{form.success}</p>{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the request action
ctx.auth_mut().request_verification()?;

// In the confirmation action
ctx.auth_mut().verify_email(&code)?;
```

## Reset a forgotten password

Use these forms on a public recovery page. The first action gives the same confirmation for known and unknown addresses. The second takes a code and a new password. Include a field named `confirmation` to check both password entries on the server. After a successful reset, sign in with the new password.

**Client**

```zidren
{#if !auth.signed_in && auth.mail_enabled}
  <form action={auth.request_password_reset}>
    <label>Email <input type="email" name="email" autocomplete="username" required /></label>
    <button>Send reset code</button>
  </form>
  <form action={auth.reset_password}>
    <label>Reset code <input name="code" autocomplete="one-time-code" required /></label>
    <label>New password <input type="password" name="password" autocomplete="new-password" required /></label>
    <button>Update password</button>
  </form>
  {#if auth.mail_preview}<p>Local inbox. Run <code>zidren mail</code> in the app directory.</p>{/if}
  {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

**Server**

```rust
// In the request action
ctx.auth_mut().request_password_reset(&email)?;

// In the confirmation action
ctx.auth_mut().reset_password(&code, &password)?;
```

Each built-in action accepts POST requests on pages that declare that form. Zidren checks the session and CSRF token. Use the Rust calls inside your own actions if you need custom responses. Keep codes and passwords out of URLs and logs.

## Production mail

See [Mail](/docs/mail.md) for custom templates, local previews, STARTTLS and sending application emails from jobs.

Production builds disable delivery by default. Configure `ZIDREN_SMTP_HOST`, `ZIDREN_SMTP_USER`, `ZIDREN_SMTP_PASSWORD` and `ZIDREN_MAIL_FROM` together for authenticated SMTP with implicit TLS on port 465. Use a bare sender address. For account emails, a bounded in-memory queue decouples delivery from the request. Queued mail is lost on shutdown and failed deliveries are logged without retries. Add upstream request limits and monitor delivery failures before deployment.

# Discord

Use Discord OAuth2 to identify a user and read the verification status of their email.

## 1. Create your Discord application

Open [Discord Developer Portal](https://discord.com/developers/applications) and sign in with the account that will manage the application.

1. Create an application or select the application you want people to see on the consent screen.
2. Open **OAuth2**, add the callback under **Redirects** and save the change.
3. Copy the client ID and client secret from the OAuth2 settings. Keep the bot token separate.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/discord/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/discord/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="discord"
ZIDREN_DISCORD_CLIENT_ID="$DISCORD_CLIENT_ID"
ZIDREN_DISCORD_CLIENT_SECRET="$DISCORD_CLIENT_SECRET"
```

To keep other providers enabled, add `discord` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `identify email`.

## Sign in with Discord

Open Studio and choose **Continue with Discord**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/discord`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "discord"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "discord");
    Ok(json!({"provider": provider}))
}
```

The `identify` scope supplies the Discord user ID. The `email` scope supplies the email address and its verification flag. A bot invitation is unnecessary. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Email is unavailable

Confirm the user verified the email on their Discord account. If the wrong screen opens, start from the Zidren sign-in link and check the OAuth2 redirect list.

If the email already belongs to another account, sign in with the original method. See [Discord OAuth2 guide](https://docs.discord.com/developers/topics/oauth2) for the provider settings.

# Dropbox

Authenticate a Dropbox user with the account information permission. File access is unnecessary.

## 1. Create your Dropbox application

Open [Dropbox App Console](https://www.dropbox.com/developers/apps) and sign in with the account that will manage the application.

1. Create a scoped application or select an existing one. Choose a name people will recognize on the consent screen.
2. Under **Permissions**, enable `account_info.read` and save the change.
3. In **Settings**, register the callback under OAuth 2 redirect URIs. Copy the **App key** as the client ID and the **App secret** as the client secret.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/dropbox/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/dropbox/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="dropbox"
ZIDREN_DROPBOX_CLIENT_ID="$DROPBOX_CLIENT_ID"
ZIDREN_DROPBOX_CLIENT_SECRET="$DROPBOX_CLIENT_SECRET"
```

To keep other providers enabled, add `dropbox` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `account_info.read`.

## Sign in with Dropbox

Open Studio and choose **Continue with Dropbox**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/dropbox`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "dropbox"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "dropbox");
    Ok(json!({"provider": provider}))
}
```

Zidren calls `users/get_current_account` to read the account ID and verified email. The Dropbox app key identifies the application. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Insufficient permissions

Check that `account_info.read` is enabled and authorize the app again after changing permissions. A manually generated access token cannot replace the app key and secret.

If the email already belongs to another account, sign in with the original method. See [Dropbox OAuth guide](https://developers.dropbox.com/oauth-guide) for the provider settings.

# GitHub

Sign in with a GitHub OAuth app. Zidren uses the numeric account ID and a verified primary email.

## 1. Create your GitHub application

Open [GitHub developer settings](https://github.com/settings/developers) and sign in with the account that will manage the application.

1. Choose **OAuth Apps** and create an OAuth app. Give it a name and enter the homepage URL of your Zidren app.
2. Enter the callback below in **Authorization callback URL** and register the application.
3. Copy the client ID and generate a client secret. Save the secret when GitHub displays it.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/github/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/github/callback` with your own host.

For separate preview and production domains, give each environment its own matching origin and OAuth app. A successful sign-in redirect should include your intended origin followed by `/_zidren/auth/github/callback` in the `redirect_uri` parameter. On [Vercel](/docs/serverless/vercel.md#database-and-github-sign-in), check the variables in the target environment and redeploy after changing them.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="github"
ZIDREN_GITHUB_CLIENT_ID="$GITHUB_CLIENT_ID"
ZIDREN_GITHUB_CLIENT_SECRET="$GITHUB_CLIENT_SECRET"
```

To keep other providers enabled, add `github` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `read:user user:email`.

## Sign in with GitHub

Open Studio and choose **Continue with GitHub**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/github`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "github"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "github");
    Ok(json!({"provider": provider}))
}
```

Zidren requests the account profile and the [email list](https://docs.github.com/en/rest/users/emails). A private primary address can work if the user grants access to email addresses. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Missing primary email

Check that the GitHub account has a verified primary email and that the grant includes `user:email`. Zidren ignores secondary addresses, even if they are verified.

If the email already belongs to another account, sign in with the original method. See [GitHub OAuth app setup](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app) for the provider settings.

# GitLab

Connect GitLab.com using a confidential application and a verified public email address.

## 1. Create your GitLab application

Open [GitLab applications](https://gitlab.com/-/user_settings/applications) and sign in with the account that will manage the application.

1. Create a new application under your user settings and enter an application name.
2. Set the **Redirect URI** below and keep **Confidential** enabled for the server-side exchange.
3. Select `openid`, `profile` and `email`. Save the application, then copy its Application ID and secret.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/gitlab/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/gitlab/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="gitlab"
ZIDREN_GITLAB_CLIENT_ID="$GITLAB_CLIENT_ID"
ZIDREN_GITLAB_CLIENT_SECRET="$GITLAB_CLIENT_SECRET"
```

To keep other providers enabled, add `gitlab` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with GitLab

Open Studio and choose **Continue with GitLab**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/gitlab`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "gitlab"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "gitlab");
    Ok(json!({"provider": provider}))
}
```

GitLab.com returns the profile from its [UserInfo endpoint](https://docs.gitlab.com/integration/openid_connect_provider/). Use the Application ID as the client ID. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Missing email claims

GitLab needs the email scope and a public email on the profile to return the required claims. Check the visibility and verification of that address. For a self-managed instance, review [custom OIDC requirements](/docs/authentication/oidc.md).

If the email already belongs to another account, sign in with the original method. See [GitLab identity provider setup](https://docs.gitlab.com/integration/oauth_provider/) for the provider settings.

# Google

Use a Google web application to sign people in with their verified account email.

## 1. Create your Google application

Open [Google Cloud](https://console.cloud.google.com/auth/clients) and sign in with the account that will manage the application.

1. Choose a project. In **Google Auth Platform**, complete the branding and audience settings. If the application is in testing, add the accounts that will try it.
2. Open **Clients** and create a client of type **Web application**.
3. Under **Authorized redirect URIs**, register the exact callback below. Save the client ID and client secret in your server environment.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/google/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/google/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="google"
ZIDREN_GOOGLE_CLIENT_ID="$GOOGLE_CLIENT_ID"
ZIDREN_GOOGLE_CLIENT_SECRET="$GOOGLE_CLIENT_SECRET"
```

To keep other providers enabled, add `google` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with Google

Open Studio and choose **Continue with Google**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/google`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "google"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "google");
    Ok(json!({"provider": provider}))
}
```

Zidren reads the Google subject, email and email verification status from UserInfo. The browser only needs to start the redirect. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Redirect URI mismatch

Compare the redirect URI in Google Cloud with the public origin and the exact callback path. An authorized JavaScript origin is a separate setting. For a test account that cannot open the consent screen, check the selected audience and the test user list.

If the email already belongs to another account, sign in with the original method. See [Google OAuth setup](https://developers.google.com/identity/protocols/oauth2/web-server) for the provider settings.

# LinkedIn

Use the Sign In with LinkedIn using OpenID Connect product for member authentication.

## 1. Create your LinkedIn application

Open [LinkedIn Developer Portal](https://www.linkedin.com/developers/apps) and sign in with the account that will manage the application.

1. Select an app or create one and complete the organization details that LinkedIn requests.
2. Under **Products**, request **Sign In with LinkedIn using OpenID Connect**. Confirm that the product is available to the app.
3. Open **Auth**, add the callback to the authorized redirect URLs, and copy the client ID and client secret.

**Callback URL**

```text
https://app.example.com/_zidren/auth/linkedin/callback
```

> **Use HTTPS** Replace `app.example.com` with the public HTTPS host of your deployment or development proxy. Forward the public Host header to Zidren.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_HTTPS="1"
ZIDREN_AUTH_URL="https://app.example.com"
ZIDREN_AUTH_PROVIDERS="linkedin"
ZIDREN_LINKEDIN_CLIENT_ID="$LINKEDIN_CLIENT_ID"
ZIDREN_LINKEDIN_CLIENT_SECRET="$LINKEDIN_CLIENT_SECRET"
```

To keep other providers enabled, add `linkedin` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with LinkedIn

Open Studio and choose **Continue with LinkedIn**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/linkedin`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "linkedin"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "linkedin");
    Ok(json!({"provider": provider}))
}
```

The integration reads the member subject, email and verification status from LinkedIn UserInfo. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Member email unavailable

LinkedIn can omit `email` or `email_verified`. Check access to the OpenID Connect product and the email scope. Offer a different sign-in method if the member profile lacks a verified address.

If the email already belongs to another account, sign in with the original method. See [LinkedIn sign-in requirements](https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2) for the provider settings.

# Slack

Add Sign in with Slack using the OpenID Connect flow for workspace members.

## 1. Create your Slack application

Open [Slack app dashboard](https://api.slack.com/apps) and sign in with the account that will manage the application.

1. Select or create a Slack app in a workspace you can use for testing.
2. In **OAuth & Permissions**, add the HTTPS callback to **Redirect URLs** and save the list.
3. Open **Basic Information** and copy the client ID and client secret from **App Credentials**.

**Callback URL**

```text
https://app.example.com/_zidren/auth/slack/callback
```

> **Use HTTPS** Replace `app.example.com` with the public HTTPS host of your deployment or development proxy. Forward the public Host header to Zidren.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_HTTPS="1"
ZIDREN_AUTH_URL="https://app.example.com"
ZIDREN_AUTH_PROVIDERS="slack"
ZIDREN_SLACK_CLIENT_ID="$SLACK_CLIENT_ID"
ZIDREN_SLACK_CLIENT_SECRET="$SLACK_CLIENT_SECRET"
```

To keep other providers enabled, add `slack` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with Slack

Open Studio and choose **Continue with Slack**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/slack`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "slack"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "slack");
    Ok(json!({"provider": provider}))
}
```

Zidren uses the Slack OpenID authorization and token endpoints. The server calls `openid.connect.userInfo` to read the verified account email. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Scope or redirect error

Keep Sign in with Slack scopes separate from permissions for bot installation. Check the HTTPS redirect URL, including its path, and confirm the workspace allows the application.

If the email already belongs to another account, sign in with the original method. See [Sign in with Slack setup](https://docs.slack.dev/authentication/sign-in-with-slack/) for the provider settings.

# Custom OIDC

Connect a trusted identity service that publishes OpenID Connect discovery metadata. The alias `work` in this guide gives your application a **Company account** sign-in button.

## 1. Register a web client

In your identity service, create a confidential web client with the authorization code flow. Enable PKCE with S256 and permit `openid`, `profile` and `email`. Register this callback on your public HTTPS origin.

```text
https://app.example.com/_zidren/auth/work/callback
```

Choose a unique alias of up to 40 lowercase letters, digits or underscores. The alias becomes the callback segment and the credential prefix. Use the same alias throughout the setup.

> **Identity stability** The alias and issuer together identify the provider. Changing either affects how existing accounts are matched. Keep them stable after launch.

## 2. Check discovery

Open the issuer's [discovery document](https://openid.net/specs/openid-connect-discovery-1_0.html). For this example the document is at `https://login.example.org/realms/company/.well-known/openid-configuration`.

- The `issuer` value must match the configured issuer exactly.
- Authorization, token and UserInfo endpoints must use HTTPS on the issuer's origin, without embedded credentials, query strings or fragments.
- The provider must advertise `S256` in `code_challenge_methods_supported` and accept client secret POST or Basic authentication.
- UserInfo must return a stable string `sub`, an email and boolean `email_verified: true`.

## 3. Configure Zidren

Replace both example domains and supply the credentials through the server environment. Use the issuer URL itself for `ZIDREN_WORK_ISSUER`. Preserve the public Host header through your HTTPS proxy.

```sh
ZIDREN_HTTPS="1"
ZIDREN_AUTH_URL="https://app.example.com"
ZIDREN_AUTH_PROVIDERS="oidc:work"
ZIDREN_WORK_NAME="Company account"
ZIDREN_WORK_ISSUER="https://login.example.org/realms/company"
ZIDREN_WORK_CLIENT_ID="$WORK_CLIENT_ID"
ZIDREN_WORK_CLIENT_SECRET="$WORK_CLIENT_SECRET"
```

Restart the server. For two issuers, use distinct aliases such as `oidc:work,oidc:partners` and configure both prefixes separately.

## Sign in

Use the alias `work` in application code. The `oidc:` prefix belongs only in the environment variable.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/work`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "work"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    Ok(json!({"providers": ctx.auth().providers()}))
}
```

## Troubleshooting

If startup fails, check the exact issuer, its TLS certificate and the discovery fields above. Zidren rejects discovery redirects and endpoints on other origins. If sign-in fails after consent, check that the UserInfo service returns the required claims. Avoid logging tokens and callback query strings.

# Payments

Connect a payment provider to a Zidren account. Customers can pay once, start a subscription and manage their billing details. Build the page in `.zidren` and handle payment events in Rust.

## Providers

| Provider | Supported flows | Setup |
| --- | --- | --- |
| [Stripe](/docs/payments/stripe.md) | Checkout, trials, plan changes, organization billing and signed webhooks | [Configure Stripe](/docs/payments/stripe.md#try-the-demo) |

## Try the demo

Run `zidren dev` in `examples/billing` and open [localhost port 3016](http://127.0.0.1:3016/). Follow the [Stripe sandbox setup](/docs/payments/stripe.md#try-the-demo) to try the full checkout flow.

## Configure plans

Define each plan on the server with an alias, payment mode and Price ID. See [plan configuration](/docs/payments/stripe.md#configure-plans) for environment variables and return URLs.

## Checkout and portal

Offer a checkout button to signed-in customers. Choose the price, currency and return URLs on the server. The page sends a plan alias.

**Client**

```zidren
{#if auth.signed_in}
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pro" />
    <button>Subscribe to Pro</button>
  </form>
  <form action={stripe.portal}>
    <button>Manage billing</button>
  </form>
{/if}
```

**Server**

```rust
use zidren_actions::{CheckoutSession, Context, Result};

pub fn call(ctx: &Context, attempt: String) -> Result<CheckoutSession> {
    ctx.stripe().idempotency_key(&attempt)?.checkout_plan("pro")
}
```

Built-in forms handle submission and redirect to the hosted page automatically. The Server tab shows an optional custom API handler for applications with their own checkout UI. See [Checkout and portal forms](/docs/payments/stripe.md#checkout-and-portal).

## List and manage subscriptions

Display the current account's subscriptions using `stripe.subscriptions`. Customers can [schedule a cancellation or restore a subscription](/docs/payments/stripe.md#list-and-manage-subscriptions) before the billing period ends.

## Promotion codes and coupons

Enable customer-entered codes with `ZIDREN_STRIPE_DISCOUNTS="pro=codes"` or apply a coupon or promotion automatically. See [discount rules](/docs/payments/stripe.md#promotion-codes-and-coupons).

## Refunds and disputes

[Refund a payment](/docs/payments/stripe.md#refunds) in full or in part, track status and [manage disputes](/docs/payments/stripe.md#disputes) from Rust. These operations require a verified merchant operator. The billing demo shows recent notifications to customers.

## Credit packs

Set `ZIDREN_STRIPE_CREDITS="pack=100"` for a one-time checkout alias. Show the balance using `payments.credits` and debit it with `ctx.payments().spend_credits(5, &operation)?`. See [verified fulfillment, retries and refunds](/docs/payments/stripe.md#credit-packs).

## Invoice history

Use `stripe.invoices` to show recent invoices. Add `stripe.invoice` and `stripe.invoice_pdf` forms to open an invoice or download a PDF after an ownership check. See [invoice actions and pagination](/docs/payments/stripe.md#invoice-history).

## Plan access and limits

Use `payments.has_plan("pro")` to show a feature to personal subscribers. Check the same requirement inside every protected server handler.

```zidren
{#if payments.has_plan("pro")}
  <a href="/projects">Open projects</a>
{/if}
```

```rust
ctx.payments().require_plan("pro")?;
ctx.payments().check_limit("projects", used)?;
```

Set `ZIDREN_PLAN_LIMITS="pro.projects=10"`. Read the current usage from the database. The check tests capacity for one more item. See [limits and concurrent writes](/docs/payments/stripe.md#plan-access-and-limits).

## Trials and plan changes

Offer a trial with `ZIDREN_STRIPE_TRIALS="pro=14"`. Use `stripe.change_plan` to send the customer to Stripe to review an upgrade or downgrade. See [trial eligibility and confirmation](/docs/payments/stripe.md#trials-and-plan-changes).

## Organization billing

Members can use the active organization's plan with `ctx.payments().organization(id)?`. Only its owner can manage billing through `ctx.stripe().organization(id)?`. [Keep personal and organization billing separate](/docs/payments/stripe.md#organization-billing).

## Rust API

Use `ctx.stripe()` for custom billing rules. The [Stripe Rust API](/docs/payments/stripe.md#rust-api) covers prices, quantities, retries and subscription ownership.

## Signed webhooks

Configure [subscription synchronization](/docs/payments/stripe.md#subscription-synchronization) to keep local plan access current. Use [verified events](/docs/payments/stripe.md#signed-webhooks) to record successful purchases. A customer can close the checkout tab before returning to your site, so grant access only after checking the payment on the server.

# Stripe

Use `stripe.checkout` and `stripe.portal` in a Zidren page or `ctx.stripe()` in Rust. Zidren bundles the client, creates a customer on first checkout or portal access and links it to the signed-in account. Guest sessions cannot use billing.

## Try the demo

Open `examples/billing` in the framework repository. The demo uses SQLite and listens on [localhost port 3016](http://localhost:3016/). Run `zidren dev` and create an account. Without a secret key, the page displays setup instructions.

In a Stripe sandbox, create recurring Prices for Pro and Basic and a one-time Price for the credit pack. Enable the [customer portal](https://docs.stripe.com/customer-management) and choose which plan changes customers may make. Run the [Stripe CLI](https://docs.stripe.com/webhooks) in another terminal for local webhook delivery.

```shellscript
stripe listen --forward-to localhost:3016/webhooks/stripe
```

Set these **server process** environment variables before starting Zidren. Replace the sample values with your sandbox key, the signing secret printed by the listener and your actual Price IDs.

```sh
STRIPE_SECRET_KEY="sk_test_REPLACE_ME" \
STRIPE_WEBHOOK_SECRET="whsec_REPLACE_ME" \
ZIDREN_STRIPE_PLANS="pro:subscription:price_PRO,basic:subscription:price_BASIC,pack:payment:price_PACK" \
ZIDREN_STRIPE_TRIALS="pro=14" \
ZIDREN_STRIPE_CREDITS="pack=100" \
ZIDREN_PLAN_LIMITS="pro.projects=10" \
ZIDREN_STRIPE_RETURN_URL="http://localhost:3016/" \
zidren dev
```

Choose **Buy a credit pack**, complete hosted Checkout in test mode and return to the page. After Stripe delivers a paid event, reload to see the new balance. Choose **Use one credit** to update the balance in place. Choose **Subscribe to Pro** to try a trial, scheduled cancellation and restoration. Create a project in the Pro workspace. Visit `/api/pro` to check the remaining capacity. The endpoint returns 403 without Pro and 422 at the project limit. Switch to Basic through the portal to check that access ends when the change becomes effective.

## Configure plans

Each comma-separated entry in `ZIDREN_STRIPE_PLANS` follows `alias:mode:price_id`. Choose a unique alias using letters, digits, underscores or hyphens. Use `payment` for one-time purchases and `subscription` for recurring prices. Built-in forms sell one unit.

`ZIDREN_STRIPE_RETURN_URL` is the destination after leaving Checkout or the portal. Optionally set `ZIDREN_STRIPE_SUCCESS_URL` to a separate destination after Checkout succeeds. Use absolute HTTPS URLs. Loopback HTTP works for local development. Built-in forms support the standard `checkout.stripe.com` and `billing.stripe.com` hosted pages.

Keep credentials in server configuration. Use the same Stripe account and mode for prices, portal settings, API keys and webhook signing secrets. Use separate databases for separate Stripe accounts. Before upgrading a deployed app, run the rebuilt executable with `migrate` to add the customer, subscription snapshot, trial, credit, merchant operation and event tables. They follow Zidren's identity storage setting.

## Checkout and portal

Add the following to a page with account sign-in. Zidren registers the actions used by the page and its components. The server selects the price and return URLs from configuration and looks up the customer from the current session. Each built-in billing action permits eight attempts per account per five minutes.

```zidren
{#if auth.signed_in}
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pro" />
    <button>Subscribe to Pro</button>
  </form>
  <form action={stripe.portal}>
    <button>Manage billing</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

All configured aliases are available to signed-in non-guest users of a checkout form. For restricted plans, use your own Rust action and check permissions there. The subscription shortcut checks for an existing subscription and directs the customer to manage it in the portal. Independent pending Checkout sessions can still race. Enforce any strict one-subscription rule in your order workflow.

## Promotion codes and coupons

Create [coupons and promotion codes in Stripe](https://docs.stripe.com/payments/checkout/discounts). Set a single discount rule per plan on the server. With the three aliases from the demo, you could use the following configuration after replacing the two example IDs.

```sh
ZIDREN_STRIPE_DISCOUNTS="pro=codes,basic=coupon:launch-25,pack=promotion:promo_EXAMPLE"
```

| Rule | Checkout experience |
| --- | --- |
| `pro=codes` | Customers enter a public code on Stripe's hosted page |
| `basic=coupon:launch-25` | Stripe applies the specified coupon ID automatically |
| `pack=promotion:promo_EXAMPLE` | Stripe applies a specific promotion code by its internal ID |

Omit a plan to leave discounts disabled. Duplicate rules and unknown plans fail configuration checks. Both `stripe.checkout` and `ctx.stripe().checkout_plan("pro")?` use these rules, including trial and organization checkout. Low-level `checkout` and portal plan changes are separate. Browser fields cannot override a rule.

Every signed-in buyer can request any configured alias through a built-in checkout form. Restrict eligible products, customers, dates and redemption counts in Stripe. Keep private offers off public aliases. Review the final amount on Stripe before paying. For a pending trial, finish or wait for expiry before changing its discount.

## List and manage subscriptions

Use `stripe.subscriptions` directly in a page or component. Zidren loads the list on routes that read it. Signed-out users, guests, unconfigured apps and accounts without a Stripe customer get an empty list without a Stripe request.

For custom Rust loaders, call `ctx.stripe().subscriptions()?` after checking the session. The result includes historical subscriptions. Inspect `status`, `cancel_at_period_end` and `items.data` with each item's `price.id` and `quantity`. The serialized result omits the Stripe customer identifier.

Use the list in `app/routes/billing/page.zidren`. Both actions verify subscription ownership on the server. Scheduling a cancellation keeps the current period in place. Restoration clears a pending cancellation before the subscription ends.

```zidren
{#each stripe.subscriptions as sub (sub.id)}
  <p>{sub.status}</p>
  {#if sub.status == "active" || sub.status == "trialing"}
    {#if sub.cancel_at_period_end}
      <form action={stripe.restore}>
        <input type="hidden" name="subscription" value={sub.id} />
        <button>Keep subscription</button>
      </form>
    {:else}
      <form action={stripe.cancel}>
        <input type="hidden" name="subscription" value={sub.id} />
        <button>Cancel at period end</button>
      </form>
    {/if}
  {/if}
{/each}
```

## Credit packs

Sell units for features such as exports or image processing. Map a one-time price to a positive number of credits in server configuration. Rebuild the app and run its `migrate` command before accepting payments.

```sh
ZIDREN_STRIPE_PLANS="pack:payment:price_PACK"
ZIDREN_STRIPE_CREDITS="pack=100"
```

Use comma-separated entries for multiple packs. Choose 1 to 1,000,000,000 credits per pack. Only `stripe.checkout` and `checkout_plan("pack")` record orders. The low-level `checkout` method leaves fulfillment to your application. Use one fixed price in one currency. A server-applied discount fixes the initial total. For a code entered during Checkout, the Stripe session and single line item must account for the entire reduction. A fully discounted order must show a verified discount and zero total. Currency changes fail verification.

```zidren
{#if auth.signed_in}
  <p>Credit balance: {payments.credits}</p>
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pack" />
    <button>Buy a credit pack</button>
  </form>
{/if}
```

Install a [signed webhook](#signed-webhooks) and subscribe to `checkout.session.completed`, `checkout.session.async_payment_succeeded` and `charge.refunded`. For a paid or fully discounted order, Zidren retrieves the [Checkout Session](https://docs.stripe.com/api/checkout/sessions/object) with line items. It verifies the customer, mode, currency, total, single price and matching PaymentIntent for a positive total. A fully discounted session can complete without a PaymentIntent. Each session can grant credits once. The credit transaction commits before your application webhook runs. Retrying a failed handler cannot grant another pack.

Read `ctx.payments().credits()?` for the balance or `ctx.payments().pack_credits("pack")?` for the configured pack size. The latter returns `None` for an alias without credits. The balance is local to the Stripe customer and test or live mode. Deleting a Stripe customer disconnects that balance.

```rust
let payments = ctx.payments();
let operation = format!("export:{}", export_id);
let charged = payments.spend_credits(5, &operation)?;
```

Choose the cost on the server and use a stable, unique ID for an authorized business operation. A new debit returns `true`. The same operation and amount return `false` without a second charge. A changed cost or insufficient balance returns a validation error. The balance check and debit share a transaction. Store job state separately so you can resume failed jobs without billing twice. A replay must never grant a second export.

To use a shared balance, select `ctx.payments().organization(id)?`. Members of the active organization can spend its credits. The owner purchases packs through `ctx.stripe().organization(id)?.checkout_plan("pack")?`.

A full refund reverses one pack, even if its webhook arrives before the payment event. Previously spent credits can leave a negative balance. New purchases repay that balance first. Handle partial refunds and disputes in your application according to your policy.

## Refunds

Rebuild your application and run the executable with `migrate` to install the merchant operations table. By default nobody has merchant access. Allow only trusted staff by pairing each existing Zidren user ID with its verified email address in server configuration. Use the exact email stored on the account.

```sh
ZIDREN_STRIPE_OPERATORS="42:billing@example.org,73:support@example.org"
```

Operators can act across customer accounts. Zidren checks the signed-in session and verified identity. Organization roles alone never grant these rights. Use a protected POST handler with CSRF protection, require confirmation and authorize the support case before calling the API. Read the customer, PaymentIntent, approved amount and operation ID from trusted server records. Never let a browser supply arbitrary refund instructions.

```rust
use zidren_actions::{Context, Refund, Result};

fn refund_order(ctx: &Context, buyer: i64, intent: &str, case: &str) -> Result<Refund> {
    let merchant = ctx.stripe().merchant_user(buyer)?;
    merchant.refund(intent, Some(500), &format!("refund:{case}"))
}
```

Use `Some(500)` for 500 minor currency units or `None` for the entire remaining amount. For organization purchases select `ctx.stripe().merchant_organization(&organization_id)?`. Zidren checks the PaymentIntent, latest charge, customer, test or live mode, payment status and remaining balance before requesting a [Stripe refund](https://docs.stripe.com/api/refunds/create). Disputed charges are blocked.

Check `merchant.get_refund(&refund.id)?` for the current status. A created refund can still be pending or fail. Subscribe to `refund.created`, `refund.updated`, `refund.failed` and `charge.refunded`. Use `event.refund()?` for PaymentIntent-backed refund snapshots. The last event carries a charge and drives full credit pack reversals. Keep the subscription cancellation and partial credit refund policies in your application.

Each write needs a distinct, stable operation ID of up to 255 bytes. Reuse it for retries across operators. Zidren records a fingerprint and the result ID in identity storage. A completed retry reads current state. Changed parameters are rejected. Unresolved writes stop retrying after 23 hours, within [Stripe's idempotency window](https://docs.stripe.com/api/idempotent_requests). If a response was lost, check Stripe before starting any replacement operation. Keep the operations table across deployments.

## Disputes

Select the same authorized merchant as for refunds. Load a dispute by its `du_...` ID, check the deadline and stage text evidence for review.

```rust
let merchant = ctx.stripe().merchant_user(buyer_id)?;
let dispute = merchant.dispute(&dispute_id)?;
let deadline = dispute.evidence_details.due_by;
let draft = merchant.stage_evidence(&dispute.id, &proof, &draft_operation)?;
```

`stage_evidence` saves up to 20,000 bytes of text in Stripe's uncategorized evidence field. Review all staged evidence in Stripe, including any previously saved files. Use a separate, explicitly confirmed action and operation ID for each decision.

| Decision | Rust call |
| --- | --- |
| [Submit staged evidence to the bank](https://docs.stripe.com/api/disputes/update) | `merchant.submit_evidence(&dispute_id, &submit_operation)?` |
| [Accept the dispute as lost](https://docs.stripe.com/api/disputes/close) | `merchant.accept_dispute(&dispute_id, &accept_operation)?` |

**Accepting a dispute is irreversible.** Never call both actions. Zidren checks the linked charge, customer, mode, response status and deadline. To attach files use the Stripe Dashboard. Raw evidence, metadata and private customer details stay out of the serialized summaries.

Subscribe to `charge.dispute.created`, `charge.dispute.updated`, `charge.dispute.closed`, `charge.dispute.funds_withdrawn` and `charge.dispute.funds_reinstated`. Read `event.dispute()?` in your signed webhook. For dispute and refund events, `event.user_id(ctx)?` and `event.organization_id(ctx)?` resolve ownership through the Stripe charge. Events can arrive out of order. Fetch current state before acting. Disputes do not automatically change credit balances.

The billing demo shows the last five signed refund and dispute notifications for the current personal account in arrival order. Merchant writes stay out of the customer demo.

## Invoice history

Open `/invoices` in the billing demo after Stripe finalizes an invoice. List recent invoices with `stripe.invoices`. Zidren fetches up to ten entries on routes using this field. Signed-out users, guests, unconfigured apps and accounts without a Stripe customer see an empty list.

```zidren
{#each stripe.invoices as invoice (invoice.id)}
  <p>{invoice.number} / {invoice.formatted_total} / {invoice.status}</p>
  {#if invoice.can_open}
    <form action={stripe.invoice}>
      <input type="hidden" name="invoice" value={invoice.id} />
      <button>View invoice</button>
    </form>
  {/if}
  {#if invoice.can_download}
    <form action={stripe.invoice_pdf}>
      <input type="hidden" name="invoice" value={invoice.id} />
      <button>Download PDF</button>
    </form>
  {/if}
{:else}
  <p>No finalized invoices yet.</p>
{/each}
```

The summary includes `id`, nullable `number`, `status`, `created` in Unix seconds, `currency`, `total`, `amount_paid` and `amount_remaining`. Amounts use Stripe's integer units. Use `formatted_total` for display. Drafts and private links stay out of the list. An invoice can be open, paid, void or uncollectible.

For pagination, use this handler in `app/routes/api/invoices/api.rs`. Read `data` from the response and pass `next` as `?after=in_...` for the next page. Stop when `next` is null.

```rust
use zidren_actions::{Context, InvoicePage, Result};

pub fn get(ctx: &Context) -> Result<InvoicePage> {
    ctx.stripe().invoices(10, ctx.query.get("after"))
}
```

Choose a [page size](https://docs.stripe.com/api/invoices/list) from 1 to 100. Filtering drafts can shorten a page. Zidren checks the cursor against the current customer and scans up to five consecutive pages of drafts before returning an error. For organization invoices, call `ctx.stripe().organization(id)?.invoices(10, None)?` as the active owner.

Each form requests a fresh link by ID. The server verifies the customer, mode, invoice ID and status again. Only HTTPS links on `invoice.stripe.com` are supported. In Rust, `invoice_url(id)?` and `invoice_pdf(id)?` return private [Stripe invoice links](https://docs.stripe.com/invoicing/hosted-invoice-page). Resolve these only on demand and keep them out of logs and shared caches.

## Plan access and limits

Use `payments.has_plan("pro")` for the current personal account. `payments.plans` is a list of active aliases. Both work inside components. Signed-out users and guests see an empty list. A route that only checks plans can read the local snapshot without loading the complete subscription history into the page.

```zidren
{#if payments.has_plan("pro")}
  <a href="/projects">Open projects</a>
{:else}
  <a href="/billing">See plans</a>
{/if}
```

Protect the data in the Rust handler as well. A user can send a request directly even when the button is hidden.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let payments = ctx.payments();
    payments.require_plan("pro")?;
    Ok(json!({"projects": payments.limit("projects")?}))
}
```

`ctx.payments().plans()?` returns sorted aliases. `has_plan("pro")?` returns a boolean. `require_plan("pro")?` denies missing access with HTTP 403. Only configured recurring prices on current `active` or unexpired `trialing` subscriptions grant access. Each recurring price needs a unique alias. A scheduled cancellation keeps access until the effective cancellation or period end. Missing period dates, expired periods, past-due invoices reflected in `past_due` status and one-time purchases grant no access.

Set `ZIDREN_PLAN_LIMITS="basic.projects=1,pro.projects=10"`. The highest matching limit wins. `limit("projects")?` returns `None` for a missing rule. Zero is a valid limit.

```rust
let used = 9; // Read actual usage from your database.
ctx.payments().check_limit("projects", used)?;
```

`check_limit` checks room for one more item. Missing rules return HTTP 403 and reaching a limit returns HTTP 422. It does not reserve a slot. For concurrent writes, enforce the count in the same transaction or conditional write as the insertion. The demo uses a single SQLite statement in `app/routes/server.rs`.

## Trials and plan changes

`ZIDREN_STRIPE_TRIALS="pro=14"` offers a 14-day trial on a first subscription through `checkout_plan` and `stripe.checkout`. Configure 1 to 730 days per recurring alias. Customers with subscription history, including a canceled subscription, go to regular Checkout. Always let the customer review the terms. The low-level `checkout` method has no automatic trial.

Pending trials share one attempt per Stripe customer and mode. Retrying the same plan reuses its Stripe idempotency key. A different trial stays blocked while the first is pending. An abandoned session expires after an hour. Allow five more minutes before starting another trial. The trial is scoped to the Stripe customer, so apply your own account abuse controls.

For upgrades and downgrades, enable subscription updates for the target prices in your Stripe portal. Insert this form inside the subscription loop and choose a different recurring alias.

```zidren
<form action={stripe.change_plan}>
  <input type="hidden" name="subscription" value={sub.id} />
  <input type="hidden" name="plan" value="basic" />
  <button>Review Basic</button>
</form>
```

`ctx.stripe().change_plan(id, "basic")?` opens the same [Stripe confirmation flow](https://docs.stripe.com/customer-management/portal-deep-links) and returns a portal session. Zidren checks ownership, requires one active or trialing subscription item with a quantity and preserves that quantity. Restore any scheduled cancellation first. Stripe shows the cost before confirmation. Access changes after synchronization.

## Organization billing

Personal billing remains separate when the user switches organizations. Built-in forms and template helpers always use the personal account. Select the active organization explicitly in Rust using the ID of the organization that owns the requested resource.

```rust
let access = ctx.payments().organization(&organization_id)?;
access.require_plan("pro")?;
access.check_limit("projects", used)?;
```

Current members can use the organization's plan. Only its owner can manage the organization's separate Stripe customer, including after an ownership transfer.

```rust
let billing = ctx.stripe().organization(&organization_id)?;
let portal = billing.billing_portal()?;
```

Use `billing.checkout_plan("pro")?` or `billing.change_plan(id, "basic")?` in the corresponding owner actions. Webhooks can resolve the organization with `event.organization_id(ctx)?`.

## Rust API

Use `ctx.stripe()` inside an authenticated handler. For a JSON endpoint, save this example in `app/routes/api/checkout/api.rs`. The caller supplies one unique attempt ID per purchase and reuses it on a retry. Apply access checks and rate limits appropriate for your endpoint.

```rust
use zidren_actions::{CheckoutSession, Context, Result};

pub fn call(ctx: &Context, attempt: String) -> Result<CheckoutSession> {
    ctx.stripe().idempotency_key(&attempt)?.checkout_plan("pack")
}
```

| Method | Behavior |
| --- | --- |
| `checkout_plan("pro")` | Start configured Checkout and return `id` and `url` |
| `checkout(price, StripeMode::Payment, 2, success, cancel)` | Choose a server-owned price and quantity from 1 to 10000. Use `StripeMode::Subscription` for recurring prices |
| `billing_portal()` or `portal(return_url)` | Create a hosted portal session for this account |
| `subscriptions()` | Fetch all pages of subscriptions from Stripe |
| `cancel_subscription(id, true)` | Schedule cancellation at period end |
| `cancel_subscription(id, false)` | Cancel immediately. Require explicit confirmation in your app |
| `invoices(10, None)` | Read a page of finalized invoice summaries |
| `invoice_url(id)` or `invoice_pdf(id)` | Retrieve a private link for an owned invoice |
| `change_plan(id, "basic")` | Review a change to another configured recurring price |
| `organization(id)?` | Manage billing for the active organization as its owner |
| `restore_subscription(id)` | Clear a scheduled cancellation |

For custom Checkout calls, import `StripeMode` from `zidren_actions`. Read prices, quantities and redirect destinations from trusted server data. Each POST uses an [idempotency key](https://docs.stripe.com/api/idempotent_requests). Built-in forms reuse the attempt on resubmission of the same form. In Rust, `idempotency_key` lets you reuse the key across requests. A fresh call without an explicit key starts a fresh attempt.

## Signed webhooks

Create `app/routes/webhooks/stripe/api.rs` and register `https://your-domain.example/webhooks/stripe` as a Stripe snapshot event destination. Use the signing secret for that destination in production. Keep `post` and `call` on separate routes. Middleware still runs, so allow this route without a user session.

**POST** `/webhooks/stripe`

```rust
use zidren_actions::{Context, Data, Result, StripeEvent, json};

pub fn webhook(ctx: &Context, event: StripeEvent) -> Result<Data> {
    let session = &event.data.object;
    if matches!(
        event.event_type.as_str(),
        "checkout.session.completed" | "checkout.session.async_payment_succeeded"
    ) && session["payment_status"] == "paid"
        && let Some(user) = event.user_id(ctx)?
        && let Some(id) = session["id"].as_str()
    {
        ctx.db.execute(
            "INSERT INTO billing_receipts(session_id,user_id) VALUES(?1,?2)
             ON CONFLICT(session_id) DO NOTHING",
            (id, user),
        )?;
    }
    Ok(json!({"received": true}))
}
```

The example records a receipt in SQLite. Add this migration under `database/migrations/001_receipts.sql`.

```sql
CREATE TABLE billing_receipts (
    session_id TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE
);
```

Zidren checks the [signature over the raw body](https://docs.stripe.com/webhooks/signature), a five-minute timestamp window and the event's test or live mode before calling your handler. The API body limit is 64 KiB. Webhooks run without a browser session or CSRF token. `event.user_id(ctx)?` resolves a known `data.object.customer` string and returns `None` for an unmapped customer.

Successful deliveries are deduplicated by event ID across the identity database. A failed handler returns HTTP 500 and releases the claim for another attempt. Concurrent deliveries get a retryable error while processing. An abandoned claim can be recovered after five minutes. Keep handlers short. Make side effects idempotent by business identifier as well, since multiple event IDs can represent the same checkout.

> A redirect alone cannot establish payment. Before granting access, verify the purchased items, amount, currency, customer and payment state against your order. See [Stripe's fulfillment guide](https://docs.stripe.com/checkout/fulfillment). The demo records receipts and uses built-in fulfillment for configured credit packs.

## Subscription synchronization

Register `checkout.session.completed`, `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`, `customer.subscription.paused`, `customer.subscription.resumed`, `invoice.paid`, `invoice.payment_failed` and `customer.deleted`. Also register `checkout.session.async_payment_succeeded` for delayed purchases.

For mapped customers, Zidren refreshes the local snapshot before your handler on subscription events, completed subscription Checkout and the two invoice events. It reads current Stripe state because [events can arrive out of order](https://docs.stripe.com/webhooks#event-ordering). Customer deletion removes the mapping and snapshot. Only the server stores the snapshot.

`stripe.subscriptions` and `ctx.stripe().subscriptions()?` refresh from Stripe. Plan checks use the local snapshot for up to an hour, then refresh on demand. A missed webhook can delay a change until the next refresh. Expired periods and trial dates are checked on each read. A failed refresh invalidates the snapshot, so a later check must refresh successfully before granting access. Retry failed webhook deliveries. An already open page reflects changes on its next server render.

# Storage

Use `ctx.storage()` in Rust to save files for the signed-in user. Start with a local directory and switch to Amazon S3, Cloudflare R2 or MinIO through server settings. Zidren bundles the Rust dependencies and browser controls.

## Providers

Choose one driver per server process. The upload form and Rust API stay the same across providers.

| Provider | Driver | Where files live |
| --- | --- | --- |
| [Local disk](/docs/storage/local.md) | `local` | A private directory on the server, enabled by default |
| [Amazon S3](/docs/storage/s3.md) | `s3` | A private bucket in your AWS region |
| [Cloudflare R2](/docs/storage/r2.md) | `r2` | An R2 bucket behind your account's S3 API endpoint |
| [MinIO](/docs/storage/minio.md) | `minio` | A bucket on your own S3-compatible server |

> **Existing files** Try a new provider with a separate demo database before changing an existing deployment.

## Try the demo

From the framework checkout, run the [file library](https://github.com/zidren-lab/zidren/tree/main/examples/storage).

```sh
cd examples/storage
zidren dev
```

Open [localhost:3017](http://127.0.0.1:3017/), create an account and drop a file. Choose **Keep original** for a download or convert an image for an inline preview. Use **Share 15 min** and open the link in a private window. Choose **Revoke** and try the same link again.

## Upload a file

Add a multipart form to a page with authentication. The compiler supplies the POST method, encoding, action name and CSRF token. Use a distinct action name for uploads. Pair `page.zidren` with the adjacent `server.rs` shown in the Server tab. A logical folder name can contain 1 to 64 ASCII letters, digits, underscores or hyphens. Ownership applies across folders.

**Client**

```zidren
{#if auth.signed_in}
  <form action={actions.upload} multipart>
    <label data-dropzone>
      Choose or drop a file
      <input type="file" name="file" required />
      <img data-preview hidden alt="Selected image" />
      <span data-filename></span>
    </label>
    <progress data-progress hidden aria-label="Upload progress"></progress>
    <button>Upload</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
  {#each data.files as file (file.id)}
    <a href={file.url} download>{file.name}</a>
  {/each}
{/if}
```

**Server**

```rust
use zidren_actions::{Context, Data, Error, Form, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    if ctx.user.is_none() {
        return Ok(json!({"files": []}));
    }
    Ok(json!({"files": ctx.storage().list("documents")?}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    ctx.storage().upload("documents", form.file("file")?)?;
    Ok(())
}
```

`form.file("file")?` requires exactly one file. For a multiple input, iterate over `form.files("file")`. Each `Upload` exposes `name()`, `size()` and `bytes()`. Validate application-specific requirements before saving. Each save is independent.

## Browser controls

The controls are optional. Hybrid and client pages submit in place. Server-only pages use native multipart forms and full navigation.

- `data-dropzone` wraps a file input. A drop selects the first file or the entire selection for a multiple input.
- `data-filename` shows the selected names. An `img` with `data-preview` shows the first PNG, JPEG or WebP selection locally.
- `progress` with `data-progress` tracks bytes sent to Zidren. Processing and storage can continue after 100 percent. The form has `aria-busy="true"` until the action finishes.

## Resize images

Use `upload_image` to decode PNG, JPEG or WebP, apply image orientation and scale down proportionally. The maximum side is 1 to 1600 pixels. Small images keep their dimensions. Choose `ImageFormat::WebP` or `ImageFormat::Avif` for the output.

```rust
use zidren_actions::ImageFormat;

let avatar = ctx.storage().upload_image(
    "avatars", form.file("photo")?, 512, ImageFormat::WebP,
)?;
```

Only re-encoded images can display inline through `<img src={file.url} alt={file.name} />`. Originals download as binary attachments regardless of the filename or browser-supplied type. The decoder rejects inputs over 8192 pixels on either side, 12 million pixels or 48 MiB of decoded pixel data.

## Manage private files

`upload`, `upload_image` and `get(id)` return a serializable `StoredFile` with `id`, `name`, `mime`, `size` in bytes, `url`, `created` in Unix seconds and `shared`. Use `list(folder)` for the current user's files, newest first. The private URL accepts GET and HEAD at `/_zidren/files/{id}`. Another account receives 404.

```rust
let storage = ctx.storage();
let document = storage.get(id)?;
let link = storage.temporary_url(&document.id, 900)?;
```

`temporary_url` returns a root-relative link for anyone who has the token. Use a lifetime of 1 to 86400 seconds. Prefix the link with your trusted application origin when sharing outside the app. Generating a new link invalidates the previous one. Avoid logging query strings or exposing links to analytics.

- Call `ctx.storage().revoke(id)?` to disable the current link and keep the file.
- Call `ctx.storage().delete(id)?` to remove the object and metadata. Previously downloaded copies remain with their recipients.

## Limits and deployment

- Multipart actions require an active, non-guest account and session CSRF token. Built-in auth and payment forms do not accept files. Regular URL-encoded and JSON requests retain their 64 KiB limit.
- Each multipart request allows 128 parts, 8 MiB total file data and 64 KiB of extra space for text and framing. Files must be nonempty to save. The server buffers requests with a 60-second read timeout and four concurrent upload slots. Oversized files return HTTP 413.
- Each account can store 100 files and 100 MiB across all folders. Image outputs also have an 8 MiB limit. Add rate limits and content scanning as needed for your application.
- Metadata and SHA-256 checksums live in the identity database. SQLite is the default. With `ZIDREN_AUTH_STORAGE=orm`, metadata follows the configured PostgreSQL, MySQL or MariaDB database. Rebuild existing apps and run the new binary's `migrate` command before serving requests.
- Back up both the identity database and objects. Changing the directory, driver, endpoint or bucket does not move files. Zidren checks the original storage location before reading or deleting. Object writes and database commits are separate operations. Reconcile orphaned objects after interrupted writes or direct database changes.

# Local disk

Zidren saves uploads on the application server by default. You can run the [file library demo](/docs/storage.md#try-the-demo) without credentials or a separate storage service.

## 1. Choose a directory

The default path is `.zidren/storage` under the server's working directory. For deployment, choose a persistent volume outside the public directory and build artifacts. Give the app account permission to read, write and delete files there.

## 2. Configure Zidren

Skip this step to keep the default. For a custom location, set these values in the server environment and restart Zidren.

```sh
ZIDREN_STORAGE_DRIVER=local
ZIDREN_STORAGE_DIR=/srv/myapp/files
```

> **Persistent storage** Keep the same absolute path across releases. Changing it leaves old objects at their original location. Back up the directory together with the identity database.

## Save an attachment

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label>Attachment <input type="file" name="file" required /></label>
  <button>Upload</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
use zidren_actions::{Context, Error, Form, Result};

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    ctx.storage().upload("documents", form.file("file")?)?;
    Ok(())
}
```

## Verify the setup

Upload a small file in the [demo](/docs/storage.md#try-the-demo), then inspect the directory. Zidren uses the file ID as the disk name. Logical folders such as `documents` live in the database. Restart the server and download the file with the same account.

If a download fails after a restart, check the working directory, the configured storage path and the identity database. A directory inside `public` or `dist/public` is rejected.

# Amazon S3

Store private documents in an Amazon S3 bucket. The Zidren server signs object requests and handles downloads through your application.

## 1. Prepare a bucket

1. [Create a general purpose bucket](https://docs.aws.amazon.com/AmazonS3/latest/userguide/GetStartedWithS3.html) or select an existing one. Keep public access blocked.
2. Record the bucket name and region. Zidren writes objects under `zidren/`.
3. Give the application identity [object permissions](https://docs.aws.amazon.com/AmazonS3/latest/userguide/using-with-s3-policy-actions.html) for `s3:PutObject`, `s3:GetObject` and `s3:DeleteObject` on `arn:aws:s3:::myapp-private/zidren/*`. Replace the sample bucket name.

## 2. Configure Zidren

Set these variables in the server environment. Replace the sample bucket and region, supply the keys through your secret manager and restart the app. Leave `ZIDREN_STORAGE_ENDPOINT` unset for the standard regional endpoint.

```sh
ZIDREN_STORAGE_DRIVER=s3
ZIDREN_STORAGE_BUCKET=myapp-private
ZIDREN_STORAGE_REGION=eu-central-1
ZIDREN_STORAGE_ACCESS_KEY_ID="<access-key-id>"
ZIDREN_STORAGE_SECRET_ACCESS_KEY="<secret-access-key>"
```

> **Temporary credentials** Also set `ZIDREN_STORAGE_SESSION_TOKEN` to the matching session token. Refresh all three values before expiry and restart the process. Keep credentials on the server.

## Upload a document

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label>Document <input type="file" name="file" required /></label>
  <progress data-progress hidden aria-label="Upload progress"></progress>
  <button>Upload</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
use zidren_actions::{Context, Error, Form, Result};

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    let document = form.file("file")?;
    ctx.storage().upload("documents", document)?;
    Ok(())
}
```

## Verify the setup

Start the [file library demo](/docs/storage.md#try-the-demo) with these settings. Upload a document, check for `zidren/<file-id>` in the bucket and download it from the library. Delete the test file from Zidren to check delete permissions.

If S3 redirects a request, verify the bucket region. Zidren rejects redirects. For access errors, check the key pair, the session token if used, and the object prefix in the policy.

# Cloudflare R2

Use an R2 bucket for private uploads. This example converts a profile image to WebP before saving it.

## 1. Create R2 credentials

1. Open R2 in the Cloudflare dashboard and create or select a private bucket.
2. Follow [Cloudflare's R2 token guide](https://developers.cloudflare.com/r2/api/tokens/) to create a token with **Object Read and Write** permission scoped to that bucket.
3. Save the access key ID and secret access key on the server. Copy the S3 API endpoint for the bucket's jurisdiction.

## 2. Configure Zidren

Set these variables in the server environment and restart the app. Replace the sample bucket, endpoint and key placeholders. The R2 driver defaults to region `auto`.

```sh
ZIDREN_STORAGE_DRIVER=r2
ZIDREN_STORAGE_BUCKET=myapp-private
ZIDREN_STORAGE_REGION=auto
ZIDREN_STORAGE_ENDPOINT=https://ACCOUNT_ID.r2.cloudflarestorage.com
ZIDREN_STORAGE_ACCESS_KEY_ID="<r2-access-key-id>"
ZIDREN_STORAGE_SECRET_ACCESS_KEY="<r2-secret-access-key>"
```

> **Endpoint** Use the S3 API origin without a bucket path. For example, an EU jurisdiction bucket uses `https://ACCOUNT_ID.eu.r2.cloudflarestorage.com`. Leave public access disabled.

## Store a resized image

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label data-dropzone>
    Choose or drop a photo
    <input type="file" name="photo" accept="image/png,image/jpeg,image/webp" required />
    <img data-preview hidden alt="Selected photo" />
  </label>
  <button>Upload</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
use zidren_actions::{Context, Error, Form, ImageFormat, Result};

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    ctx.storage().upload_image(
        "avatars", form.file("photo")?, 512, ImageFormat::WebP,
    )?;
    Ok(())
}
```

## Verify the setup

Try a PNG in the [file library demo](/docs/storage.md#try-the-demo) with WebP selected. Confirm the preview loads and the object appears under `zidren/` in R2. The demo uses a 1200 px limit. The example above uses 512 px and the `avatars` folder, so use `ctx.storage().list("avatars")?` in your loader.

For authentication errors, verify that the endpoint and keys belong to the same account and that the token covers the bucket. For an image validation error, check the [input formats and dimensions](/docs/storage.md#resize-images).

# MinIO

Connect Zidren to an S3-compatible MinIO server you operate. The example uses a loopback endpoint for development.

## 1. Prepare MinIO

1. Confirm the application server can reach the MinIO S3 API. Use the API port for object requests and reserve the web console for administration.
2. Create a private bucket. If your MinIO client already has a `dev` alias, use [mc mb](https://docs.min.io/aistor/reference/cli/mc-mb/) to create it.
3. Issue a dedicated application key pair with permission to read, write and delete objects under `zidren/` in that bucket.

```sh
mc mb dev/myapp-private
```

## 2. Configure Zidren

Set these variables in the server environment and restart the app. Use the region configured on MinIO and replace both key placeholders with the application credentials.

```sh
ZIDREN_STORAGE_DRIVER=minio
ZIDREN_STORAGE_BUCKET=myapp-private
ZIDREN_STORAGE_REGION=us-east-1
ZIDREN_STORAGE_ENDPOINT=http://127.0.0.1:9000
ZIDREN_STORAGE_ACCESS_KEY_ID="<minio-access-key>"
ZIDREN_STORAGE_SECRET_ACCESS_KEY="<minio-secret-key>"
```

> **Remote access** Zidren accepts HTTP on loopback only. For a remote server use an HTTPS origin such as `https://objects.example.com` without a bucket path, query or credentials. Zidren uses path-style requests and rejects redirects.

## Upload multiple files

Use this form in a signed-in page and add the Server example to its adjacent `server.rs`. See the [complete loader and action](/docs/storage.md#upload-a-file) to list saved files.

**Client**

```zidren
<form action={actions.upload} multipart>
  <label data-dropzone>
    Choose files
    <input type="file" name="files" multiple required />
    <span data-filename></span>
  </label>
  <button>Upload</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
use zidren_actions::{Context, Error, Form, Result};

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "upload" {
        return Err(Error::Forbidden);
    }
    let files = form.files("files");
    if files.is_empty() {
        return Err(zidren_actions::invalid("Choose at least one file."));
    }
    for file in files {
        ctx.storage().upload("documents", file)?;
    }
    Ok(())
}
```

## Verify the setup

First upload a single file through the [file library demo](/docs/storage.md#try-the-demo). Check the bucket with `mc ls dev/myapp-private/zidren/`, download the file, then delete it from the library.

The example above accepts multiple files within the [combined 8 MiB limit](/docs/storage.md#limits-and-deployment). Each save commits separately. If a later upload fails, earlier files remain available.

For connection errors inside a container, remember that `127.0.0.1` points to the container running Zidren. Configure an HTTPS endpoint reachable from that container.

# Deployment

Choose a target based on where the application runs and whether requests need a Rust server.

| Target | Command | Output |
| --- | --- | --- |
| [Docker](/docs/deployment/docker.md) | `zidren deploy --docker` | Linux build context in `dist/docker/` |
| [Native executable](/docs/deployment/native.md) | `zidren deploy` | `dist/zidren-app` or `dist/zidren-app.exe` |
| [Static hosting](/docs/deployment/static.md) | `zidren build --static` | Public HTML and assets in `dist/static/` |

## Serverless targets

| Target | Build location | Page rendering |
| --- | --- | --- |
| [Vercel via GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) | GitHub runner with a cached executable | Static files and Rust rendering on demand |
| [Vercel Git import](/docs/serverless/vercel.md#import-a-git-repository-into-vercel) | Vercel on connected pushes | Static files and Rust rendering on demand |

Use [local prebuilding](/docs/serverless/vercel.md#prebuild-locally-and-reuse-the-rust-backend) to prepare Vercel output on your own machine. Compare [feature support](/docs/serverless.md#what-changes-on-serverless) before choosing a provider.

## Build and run

Use Docker or a native executable for authentication, database access, server actions and background jobs. Run `zidren check` first. The [native guide](/docs/deployment/native.md) covers executable replacement and rollback. The [Docker guide](/docs/deployment/docker.md) covers image builds and persistent volumes.

## Static site generation

Publish the contents of `dist/static/` for public sites that run without a server. Follow the [static hosting guide](/docs/deployment/static.md) to preview the export and configure directory indexes.

### Dynamic paths

Zidren follows rendered links to discover dynamic pages. List additional URLs in [static.paths](/docs/deployment/static.md#dynamic-paths).

### Rendering and rebuilds

Rebuild after content changes. See [rendering and rebuilds](/docs/deployment/static.md#rendering-and-rebuilds) for browser interactivity and query values.

## Route code splitting

Static exports select runtime features for each route, including its layouts, components and slots. Routes with identical JavaScript share the same content-hashed file. Client-routed server applications keep one shared runtime. Use [zidren analyze](/docs/cli.md#preview-and-analyze-a-build) to inspect the generated files.

## Prerendering and regeneration

For hybrid rendering with incremental static regeneration (ISR), add this table to `zidren.toml` and run `zidren build`.

```toml
[hybrid]
paths = ["/prices"]
revalidate = 60
data = { "/prices" = "feeds/prices.json" }
```

Set `<zidren:options render="server" />` in `app/routes/prices/page.zidren` and create the data file before building.

The standalone build embeds HTML for the selected public paths. Other routes still use their normal request handlers. This setting is independent of the `hybrid` rendering mode for browser interactivity. Choose pages without loaders, enhanced actions, authentication or client-side state. Never include private data in a prerendered page.

For `feeds/prices.json` containing `{"amount": 12}`, use `<p>{data.amount}</p>` in the pricing template. Keep that JSON file at the same relative path under the server's working directory for updates. On the first request after the interval in seconds, Zidren renders the page again from the current file. Requests to that page share the result. A failed refresh retains the last valid HTML. Inspect `X-Zidren-Cache` for `hit`, `regenerated` or `stale`. The default interval of zero preserves the build snapshot. The refreshed cache lives in each server process. A static file host needs a new build to publish changes.

## Workers

With memory, one server process owns the cache, jobs and schedule timing. Restarting clears all three. For shared queues with Redis or SQL, run `./dist/zidren-app worker` as a separate process alongside the web server. Configure both processes with the [same settings](/docs/cache.md#worker-behavior-and-limits). Apps that keep accounts in SQL and jobs in Redis still need the SQL migration.

## Environment and storage

- Development applies local SQLite migrations at startup. The default file is `.zidren/app.sqlite3`. Apply remote migrations explicitly with `zidren db migrate`. [ORM migrations](/docs/orm.md#migrations) have their own directory and history.
- Use numbered SQL files in `database/migrations`. Zidren applies them in filename order, records checksums and rejects changes to applied files. Add a new migration to change a deployed schema. Back up the database before applying changes.
- The standalone server uses `HOST` and `PORT`. The default host is loopback. Keep development local. For a full-stack deployment behind a trusted HTTPS proxy, configure TLS termination and set `ZIDREN_HTTPS=1` for secure, host-only cookies. This environment setting does not configure TLS.
- Run the production executable with `migrate` before starting it on a new database or deploying new migrations. Use the same storage settings for both commands. In unified mode supply both `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE=orm`. Provision the same `ZIDREN_2FA_KEY` on all servers using two-factor authentication.
- Treat templates, Rust handlers and migration SQL as trusted application source. Never expose the development server or build untrusted projects.

## Production assets

`zidren build` minifies the runtime and component styles, compacts template indentation and optimizes JavaScript and CSS in `public/`. With native navigation, static pages load no client runtime. Interactive pages load the bindings module or the version with form actions. With client navigation, hybrid and client pages share a cached module. Server-only pages skip the Zidren runtime. Each route includes styles from its own template, its layouts and their component dependencies. Identical stylesheets share a URL. Generated assets use content hashes and a one-year immutable cache. Component CSS with relative URLs stays inline to preserve the base path.

The executable serves precompressed static assets to clients that accept gzip when compression reduces the size. `zidren dev` keeps sources readable. The optimizers are part of the CLI and run at build time.

## Graceful shutdown

Zidren listens for Ctrl+C on Windows and for Ctrl+C or SIGTERM on Unix. The HTTP server stops accepting new connections, lets active requests finish and then closes the listener. This works with `docker stop`, systemd restarts and process supervisors.

Workers use the same signal handling. A job already being processed is allowed to finish before the worker exits. The idle polling delay is interruptible. Jobs that were not claimed remain queued in Redis or SQL and are available after the next worker starts. Memory queues are discarded when their process exits.

Account emails accepted before shutdown are drained before the process exits. New account emails are rejected once shutdown begins. Keep the supervisor's hard timeout longer than the longest expected request, job or SMTP connection.

# Docker

`zidren deploy --docker` generates `dist/docker/` with a Dockerfile, a locked Cargo workspace, Rust source from `app/` and embedded application assets. Cargo resolves dependencies during export. The build context contains private source code. Review it before sharing and supply secrets at runtime. If your Rust code uses `include_str!` or `include_bytes!` with extra files, add them to the context before building.

## Build and run

Build from the generated directory even if an older Dockerfile exists at the project root. For a static app configured on port 3000 run

```sh
zidren deploy --docker
docker build -t my-app:v1 dist/docker
docker run --rm -p 127.0.0.1:3000:3000 my-app:v1
```

Alternatively, `zidren deploy --image my-app:v1` exports and builds the image using the local Docker daemon. The Linux builder compiles the app inside Docker even when you export from Windows.

## Persistent storage and migrations

The runtime uses UID 10001 and works in `/data`. Mount writable persistent storage there for local SQLite and uploads. For a full-stack SQLite app behind a trusted HTTPS reverse proxy use the same volume for migrations and the server

```sh
docker run --rm -v my-data:/data my-app:v1 migrate
docker run --rm -v my-data:/data -e ZIDREN_HTTPS=1 -p 127.0.0.1:3000:3000 my-app:v1
```

Configure TLS at your proxy before setting `ZIDREN_HTTPS=1`. Adjust the container port to match `zidren.toml` or set `PORT` at runtime.

## Rollback

`zidren deploy --docker --rollback` restores the previous build context. Rebuild or run the previous image tag separately. Publishing images, transferring releases and restarting services remain separate steps.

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

# Static hosting

Run `zidren build --static` to generate HTML and assets in `dist/static/`. A static file host can serve the result without a Zidren process or a Rust toolchain. Try it with a new minimal project.

```sh
zidren new handbook
cd handbook
zidren build --static
zidren preview --port 8080
```

Open [the guide](http://127.0.0.1:8080/guide/start/). Zidren writes the homepage to `index.html`, nested pages to directories such as `guide/start/index.html`, and a custom `app/routes/404.zidren` to `404.html`. Publish the contents of `dist/static/` at the site root. Enable directory indexes and configure the host to serve `404.html` for missing URLs. Use root-relative links for consistent behavior with trailing slashes.

## Dynamic paths

If new parameter values must work immediately after deployment, use [Vercel dynamic pages](/docs/serverless/vercel.md#dynamic-pages) or a native server. Static hosting serves only the generated files.

Zidren follows rendered links that start with `/` to discover dynamic pages. For example, an index linking to `/posts/hello` and `/posts/news` generates both pages for `app/routes/posts/[slug]/page.zidren`. Links from layouts, Markdown and rendered loops work too. The build skips external links, ignores queries and fragments, and visits each URL once. Discovery stops with an error above 10,000 discovered pages or 64 levels.

Use `static.paths` for pages reachable only through client-side code or to restrict a route to specific URLs. An explicit list takes precedence for that route pattern. Other patterns can still be discovered automatically.

```toml
static.paths = ["/guide/start", "/guide/components", "/guide/routing", "/guide/cli"]
```

Put this key before any TOML table headers. Use decoded paths without query strings, fragments, trailing slashes or route group names. Each dynamic route needs at least one linked, prerendered or listed URL. A route whose only parameter is `[locale]` expands automatically for every installed dictionary. For `/[locale]/posts/[slug]`, link or list each combination, for example `/en/posts/hello` and `/ro/posts/salut`.

## Rendering and rebuilds

Zidren applies layouts, page metadata, scoped styles, translations and responsive image generation. Files from `public/` keep their URLs. Server-rendered pages without [islands](/docs/components.md#islands-and-deferred-javascript) or navigation hints need no Zidren browser runtime. Hybrid and client pages retain local interactivity. Links use full page loads on a static host. Query values are empty at build time and cannot change the exported HTML per request.

Use the executable build for Rust loaders, APIs, middleware, authentication, server actions, workers or schedules. Browser requests still need a reachable endpoint. Static files are public, so keep private data out of pages and assets.

A successful rebuild replaces the generated directory and removes stale pages. Keep manually managed files outside `dist/static/`. If rendering fails or a public file collides with an output page, the previous export stays in place.

Before publishing, check the [canonical URLs and sitemap](/docs/seo.md#verify-the-output). Include the deployment subdirectory in `seo.site_url` when hosting a project on GitHub Pages.

# Serverless deploy overview

Zidren builds public pages from your `.zidren` and Markdown sources. Add a Rust `api.rs` under `app/routes/api/` for a JSON endpoint. Zidren generates the provider entry point. You can use the Rust adapters without writing JavaScript.

## Choose a target

| Target | Pages | Backend |
| --- | --- | --- |
| [Vercel with GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) | Static HTML and dynamic pages rendered on demand | GitHub builds and caches a Rust executable. Vercel runs it |
| [Vercel Git import](/docs/serverless/vercel.md#import-a-git-repository-into-vercel) | Static HTML and dynamic pages rendered on demand | Vercel builds and runs the Rust function |
| [Static hosting](/docs/deployment/static.md) | Prerendered URLs | No function |
| [Native server](/docs/deployment/native.md) or [Docker](/docs/deployment/docker.md) | Full server rendering and loaders | Zidren's native runtime and services |

For a public profile at `/user/[id]`, choose the [Vercel Rust adapter](/docs/serverless/vercel.md#dynamic-pages) when new IDs must work immediately. Choose static hosting when the set of URLs is known at build time. For a dashboard that uses Zidren sessions, protected pages and ORM queries in a loader, choose Docker or a native executable.

## Build and request costs

GitHub Actions can reuse a prebuilt Rust function across UI changes. The first Rust build still needs Cargo on the runner. Vercel serves the uploaded files and runs the function for dynamic requests. [Build caches](/docs/serverless/vercel.md#when-rust-recompiles) and [HTTP caching](/docs/serverless/vercel.md#api-latency-and-caching) are independent.

## What changes on serverless

These limits apply to the standard generated adapters. A custom Rust backend supplies its own services and access checks.

| Feature | Behavior |
| --- | --- |
| Layouts, components, Markdown, translations and SEO | Available to rendered pages. Publish a new build to change their content |
| Dynamic parameters | Vercel Rust renders new parameter values on demand. Static builds need concrete URLs from rendered links or `static.paths` |
| Query values | Available during request-time rendering. Prerendered HTML is shared and has no request query at build time |
| Browser interactivity | State, events and API requests work. Links load full pages |
| Rust JSON APIs | Stateless handlers receive route parameters and query values. Writes support JSON decoding and validation |
| Native loaders and middleware | The exporter rejects `server.rs` and `app/middleware.rs` |
| Auth and protected pages | Built-in auth pages require the native server. Treat rendered pages as public |
| ORM, sessions, cache, storage and email | The generated API context exposes `params` and `query`. Native service methods such as `ctx.mail()` are unavailable |
| Native form actions, streaming, webhooks and realtime | Require a native server. JSON calls through `server()` are supported |
| Jobs and schedules | The exporter rejects `app/jobs.rs` and `app/schedule.rs`. There is no background worker |

Keep secrets in the provider's runtime environment. Anything in `public/` or rendered into HTML can reach the browser. A URL parameter identifies a requested value and cannot establish authorization.

## Rust API

Use your existing `api.rs` files. For example, save this handler in `app/routes/api/hello/api.rs`.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let name = ctx.query.get("name").unwrap_or("World");
    Ok(json!({ "greeting": format!("Hello, {name}!") }))
}
```

Open `/api/hello?name=Ada` to get `{"greeting":"Hello, Ada!"}`. You can also use `resource("/api/hello")` in a page. For writes, use `server()` with a typed `call` function or use a JSON handler named `post`, `put`, `patch` or `delete`. Zidren's browser runtime handles the CSRF token.

Keep handlers self-contained. The adapters include Serde, JSON, routing and the stateless subset of `zidren_actions`. For shared modules, custom dependencies or database operations, choose a native server or integrate your own [custom Rust backend](/docs/serverless/vercel.md#custom-rust-backend). Keep pages and public files outside `/api`.

## Build and publish

Run `zidren deploy --target vercel` from the directory containing `zidren.toml`. This creates a local package. Use the [Vercel guide](/docs/serverless/vercel.md) to preview and publish it. The standalone `zidren build --static` command rejects Rust API handlers.

For a handwritten JavaScript API, use `app/serverless.mjs` instead of Rust API routes. This option supports prerendered pages and the regular provider package. The Vercel prebuilt workflow requires a static site or the Rust adapter.

# Vercel

Choose where to build your application. All commands below start in the directory containing `zidren.toml`.

| Workflow | Who builds the app | What publishes it |
| --- | --- | --- |
| [GitHub Actions](#deploy-directly-from-github-actions) | A GitHub Linux runner | Run **Deploy to Cloud** for preview or production |
| [Vercel Git import](#import-a-git-repository-into-vercel) | Vercel | Push to a connected branch |
| [Local prebuild](#prebuild-locally-and-reuse-the-rust-backend) | Your machine or CI runner | Run `vercel deploy --prebuilt` |

Choose GitHub Actions to keep Rust compilation off Vercel. Vercel still runs the deployed function for API requests and dynamic pages. Check the [serverless feature table](/docs/serverless.md#what-changes-on-serverless) before choosing a target.

## Deploy directly from GitHub Actions

### 1. Prepare the project

Create or select a Vercel project. You can leave its Git integration disconnected. In your Zidren project, run

```sh
zidren deploy --target vercel --init --prebuilt
```

Commit the application sources and both generated files to the default branch.

| File | Purpose |
| --- | --- |
| `.github/workflows/zidren-vercel.yml` | Adds a manually triggered workflow using [Zidren Deploy Action](https://github.com/zidren-lab/deploy-action) |
| `vercel.json` | Sets `git.deploymentEnabled` to `false` so a push cannot start a second Vercel build |

The initializer expects a fresh configuration. Keep `app/`, `zidren.toml`, source assets and your lockfiles in Git. Leave `dist/`, `.zidren/`, `target/`, `.vercel/` and secrets out of Git. The runner generates the HTML and browser runtime from your pages. You do not need to export HTML into the repository.

### 2. Configure credentials

In GitHub, open **Settings → Secrets and variables → Actions** and add three repository secrets. You can also use GitHub environments named `preview` and `production` for separate credentials and approval rules.

| Secret | Where to get the value |
| --- | --- |
| `VERCEL_TOKEN` | Create an access token in Vercel with access to the project |
| `VERCEL_ORG_ID` | The ID of the team or account that owns the project |
| `VERCEL_PROJECT_ID` | The project ID in Vercel project settings |

You can also run `npx vercel link` locally and select the existing project. Read `orgId` and `projectId` from `.vercel/project.json`. The action takes these IDs from the secrets you supply, even when Git is disconnected.

Configure runtime secrets in the matching Vercel environment. Keep them out of templates, public assets and build logs. The upload step receives the Vercel credentials. The build does not pull application secrets from Vercel.

### 3. Publish a preview

1. Open **Actions → Deploy to Cloud → Run workflow** on GitHub.
2. Select a trusted branch or tag. Choose `preview`, the default target, then run the workflow.
3. Open the deployment link in GitHub Environments. If Vercel prompts for access, sign in with an authorized account.
4. To publish to the production domain, run the workflow with `production` and the tested ref.

A push alone does not publish this workflow. The generated concurrency group cancels a running deployment when another starts. For a brand new Vercel project, check its initial production assignment before sharing the URL.

## What gets built

The generated workflow pins the action to a commit and sets `zidren-version` to the CLI version that created it. For example, Zidren 0.4.8 writes `zidren-version: '0.4.8'`. Check this input in the committed workflow. Running `zidren upgrade --cli` on your computer leaves the workflow and any custom Cargo dependencies unchanged.

The runner restores the CLI from cache or downloads the matching Linux x64 binary from [GitHub Releases](https://github.com/zidren-lab/zidren/releases) and verifies SHA-256. A missing binary or mismatched checksum stops installation. The CLI generates the application. Cargo still compiles the application's Rust function on the first build. Generated Rust exports include the Zidren libraries they use as local source dependencies.

The runner renders the frontend, prepares the Rust function if needed and uploads only [Vercel Build Output](https://vercel.com/docs/build-output-api/configuration) with `vercel deploy --prebuilt`.

| Path inside `.vercel/output/` | Contents |
| --- | --- |
| `static/` | HTML, browser JavaScript, styles and public assets |
| `config.json` | Rules for APIs, static files, dynamic pages and errors |
| `functions/api.func/executable` | Linux x64 Rust executable, when a function is needed |
| `functions/api.func/.vc-config.json` | Runtime details for Vercel |
| `functions/api.func/zidren-templates.json` | Private page instructions, layouts, translations and styles loaded once per function instance |

Keep the template bundle inside the function. Anything rendered into a response is visible to the visitor.

## When Rust recompiles

Check **Deploy to Vercel** in the GitHub Actions log. The action stores three separate caches.

| Cache | Work skipped on a hit |
| --- | --- |
| Zidren CLI | Downloading the verified CLI again |
| Rust executable | Running Cargo. Look for `Reused cached Rust function.` |
| Cargo build files | Rebuilding unchanged dependencies when the executable needs to change |

For an existing Rust function, these results assume a matching executable cache, the same CLI version and no other changes in the commit.

| Change | Rust compilation |
| --- | --- |
| HTML text or Markdown | No |
| CSS or public assets | No |
| Zidren component or layout | No |
| Dynamic page template | No |
| New UI route with an existing Rust renderer | No. Zidren updates the routes and page data |
| `api.rs` or other Rust source | Yes |
| Cargo dependencies or lockfile | Yes |

For a source project, the action excludes `app/**/*.zidren`, CSS, Markdown and HTML under `app/`, the `static/` and `public/` directories, `vercel.json` and generated page data from the executable key. Other tracked files count toward the key. Even a README or workflow edit can change the executable key. A static-only site needs no function. Adding its first dynamic route or Rust API requires an initial build. A different CLI version, toolchain, changed backend inputs or an unavailable cache can also trigger a build. Cargo may still reuse dependencies. GitHub runner minutes, cache storage and Vercel runtime usage are separate costs.

Keep Rust build inputs outside frontend-only files such as `app/**/*.zidren`, CSS, Markdown and public assets. A Rust `include_str!` that reads one of these files would make it a backend dependency invisible to the action's cache key.

To measure a cold build, use a fresh test repository or remove its Zidren caches under **Actions → Caches**. Check the log for misses on all three keys. Compare the Cargo `Finished` line with the full workflow duration. Run the same commit again to measure reuse. Deleting a shared cache affects other builds.

## Custom Rust backend

The generated Rust adapter handles public pages and stateless JSON routes. If you already maintain a Vercel Rust function that runs Zidren Auth, ORM or Mail, set `custom-backend` in the deploy step's `with` block and keep a single `zidren-version` entry. Keep the token, project, organization and target inputs.

```yaml
custom-backend: 'true'
zidren-version: '0.4.8'
```

This mode requires a root `Cargo.toml`, `api/index.rs`, `vercel.json`, `zidren.toml` and your application sources. Commit `Cargo.lock` and keep the root `public/` path free. The action renders pages into that directory, copies assets from `static/` and builds your entry point. Your manifest controls the Rust dependencies. Use the same Git tag or commit for all Zidren dependencies in a custom manifest. For example, the following dependency points to the source used by the 0.4.8 CLI.

```toml
[dependencies]
zidren-actions = { git = "https://github.com/zidren-lab/zidren.git", tag = "v0.4.8" }
```

Cargo resolves the source revision into `Cargo.lock`. The GitHub Release provides the CLI binary. The runner compiles the application's own Rust code and its dependencies when needed.

Your function must implement its own service setup, request routing and access checks. For dynamic pages, the action supplies the Rust renderer path in `ZIDREN_VERCEL_PAGES` at build time. Your entry point must include the renderer and call it for page requests. The flag alone does not connect native handlers or enable authentication. For automatic native routing and services, use a native server or Docker.

### Database and GitHub sign-in

1. Set `ZIDREN_DATABASE_URL` and `ZIDREN_AUTH_STORAGE=orm` in the intended [Vercel environment](https://vercel.com/docs/environment-variables). Use separate credentials and databases for preview and production. Keep secrets in the runtime environment.
2. Apply the [identity and application schema](/docs/orm.md#unified-storage) to that database from a trusted process. A custom function needs its own migration entry point. Publishing a prebuilt function does not initialize tables.
3. For a backend using the Zidren session API, set `ZIDREN_HTTPS=1`, `ZIDREN_AUTH_API=session`, `ZIDREN_AUTH_PROVIDERS=github` and both [GitHub credentials](/docs/authentication/github.md). Use `ZIDREN_GITHUB_CLIENT_ID` and `ZIDREN_GITHUB_CLIENT_SECRET` for the OAuth app. Set `ZIDREN_AUTH_URL` to the exact public origin, for example `https://app.example.com`. Register `https://app.example.com/_zidren/auth/github/callback` with GitHub.
4. Redeploy after editing runtime variables. Open the configured origin and test sign-in separately from the public routes. A successful public GET can run without accessing the database.

## API latency and caching

Place the [function region](https://vercel.com/docs/functions/configuring-functions/region) close to the database for session and ORM requests. A function close to the browser can still spend most of its time waiting for a distant database. Compare repeated requests over the same connection. Separate the first invocation from subsequent requests.

Build caches speed up deployment. They have no effect on HTTP responses. The generated Rust API sends `Cache-Control: no-store` on successful responses. A custom function can opt into [Vercel CDN caching](https://vercel.com/docs/caching/cache-control-headers) for a public, session-independent response. For example, these response headers let Vercel reuse a successful public GET for five minutes while browsers revalidate.

```http
Cache-Control: public, max-age=0, must-revalidate
Vercel-CDN-Cache-Control: public, s-maxage=300
```

Apply these headers only to explicitly public routes with identical responses for all visitors at that URL. Keep sessions, CSRF tokens, user data, writes and errors out of shared caches. Inspect `x-vercel-cache` on repeated requests. A `HIT` measures delivery from cache. To time Rust code, instrument the function with `Server-Timing` and inspect a request that actually ran the function.

## Dynamic pages

Save this as `app/routes/user/[id]/page.zidren`.

```html
<h1>User {params.id}</h1>
<p>Selected tab: {query.tab}</p>
```

Deploy once and visit `/user/42?tab=activity` and `/user/123?tab=posts`. The Rust adapter matches the path and renders the page with the current parameters, query, layouts and components. No `api.rs` or list of IDs is required. The ID is URL input. Check record existence and access permissions in an authenticated backend before returning private data.

To prerender selected URLs, put this setting before the first table in `zidren.toml`.

```toml
static.paths = ["/user/42"]
```

In a prebuilt deployment, existing static files take priority over the dynamic page fallback. Now `/user/42` serves shared HTML generated without request query values. A new ID such as `/user/999` still renders on demand. Leave query-dependent pages out of prerendering and check which paths rendered links discover.

Dynamic pages handle `GET` and `HEAD`. Rust JSON endpoints stay under `/api`. The adapter does not execute `server.rs` loaders, middleware or protected native page routes. See the [API example](/docs/serverless.md#rust-api).

## Import a Git repository into Vercel

Use this option for automatic builds on Vercel. Add your pages and Rust handlers first, then run

```sh
zidren deploy --target vercel --init
```

1. Commit and push `vercel.json` with the application. For Rust functions include the generated `Cargo.toml` and `api/index.rs`.
2. In Vercel, choose **Add New → Project** and import the repository.
3. Set **Root Directory** to the directory containing `zidren.toml`. Choose **Other** for **Framework Preset** and leave command overrides disabled.
4. Configure environment variables and click **Deploy**.

The generated install command downloads the matching Linux CLI and verifies its checksum. Static projects publish `dist/static/`. Rust projects publish `dist/vercel/public/` and compile a function on Vercel. The GitHub Actions cache does not apply to this workflow.

### If the first deployment doesn't start

If **Deployments** is empty after import, open the **⋯** menu beside the heading and choose **Create Deployment**. Enter the production branch, usually `main`, and confirm. See [manual deployments by branch or commit](https://vercel.com/changelog/manually-create-deployments-by-commit-or-branch-in-the-dashboard).

## Prebuild locally and reuse the Rust backend

For Rust functions, install the Linux x64 target once.

```sh
rustup target add x86_64-unknown-linux-musl
```

Linux x64 also needs a musl C compiler such as `musl-tools` on Ubuntu. On other hosts install Zig on your PATH and run `cargo install cargo-zigbuild --locked`. Static-only sites can skip the Rust target setup.

```sh
zidren deploy --target vercel --prebuilt
cd dist/vercel-prebuilt
npx vercel deploy --prebuilt
```

The Zidren command prepares the package locally. The Vercel command publishes a preview. Link the existing project when prompted. Add `--prod` to the last command to publish to production.

Retain `.zidren/vercel-build/` for a source project or `target/zidren-vercel/` for a standalone Rust export. Cargo checks the inputs and can reuse the executable. Rust builds use two jobs by default. Set `CARGO_BUILD_JOBS=1` to limit parallel work. Share build caches only between trusted builds with compatible toolchains.

## Publish a local package

To let Vercel compile your package, or when using the optional JavaScript adapter, run

```sh
zidren deploy --target vercel
cd dist/vercel
npx vercel dev
```

Stop the local server and run `npx vercel deploy` for a preview or `npx vercel deploy --prod` for production. The package can contain Rust source and private templates. Publish through the provider CLI and keep only public assets in `public/`.

## Verify the deployment

1. Visit a static page, then open a dynamic URL directly in a new tab. Use an ID absent from the prerendered paths.
2. If you added the example API, open `/api/hello?name=Ada`. Check for a JSON response and the expected greeting.
3. Edit a dynamic template and run the same workflow again. Look for `Reused cached Rust function.` in the build log and check the new text at the same URL.

| Symptom | What to check |
| --- | --- |
| A push creates no deployment | The generated GitHub workflow runs manually. Use **Run workflow**. For Vercel Git import, check the project's **Deployments** tab |
| The CLI download fails | Check that the selected release includes the Linux x64 musl binary and its matching SHA-256 file |
| A new ID returns 404 | Check the route directory, the generated rules in `config.json` and whether the Rust function was included |
| A page ignores the query string | Look for a matching prerendered file in `static/`. Its HTML is shared across requests |
| The function reports a missing page bundle | Check that `zidren-templates.json` was packaged with the executable and that both use a compatible format |
| A UI edit triggers Cargo | Check the cache result, selected CLI, lockfile, toolchain and other tracked files in the same commit |
| The build cannot find a Zidren crate on crates.io | In a custom manifest, check each Git or local path dependency. For a generated export, keep its bundled crate directories |
| Public routes work but sign-in fails | Check the deployment environment, database schema, session endpoints and OAuth origin. Preview and production can have different settings |
| GitHub redirects to an old preview | Check `ZIDREN_AUTH_URL` and the registered callback URL, then redeploy the affected environment |

## Restore a local package

From the application root, use `zidren deploy --target vercel --prebuilt --rollback` for Build Output or `zidren deploy --target vercel --rollback` for a source package. Each command swaps the last two local exports. Publish the restored package separately to change the live deployment.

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

# AI guide

## Choose a format

- [Full manual](/docs.md) includes every guide and code example in one Markdown document.
- [llms.txt](/llms.txt) lists individual Markdown URLs for selective retrieval.
- [llms-full.txt](/llms-full.txt) contains the same text as the full manual.

Open any documentation page and choose **Copy Markdown** to paste just that topic into a chat. Use the Markdown link for a raw response without HTML or JavaScript.

## Prompt for a coding assistant

```text
Build [describe your app] with Zidren.
Read https://zidren.org/llms.txt and follow the relevant guides.
Run zidren check and test the changed routes with zidren dev.
```

## Check generated code

Verify props, action names, form fields and loader keys against the templates. Test both direct visits and form submissions. Review generated Rust and SQL before building.
