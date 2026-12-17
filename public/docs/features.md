# Feature index

Use this index to find a working example or jump to the relevant reference. Press **Ctrl K** or **Command K** to search the manual by feature, file or command.

## Development features

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build).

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
