<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren.svg">
    <img src="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren.svg" alt="Zidren" width="290">
  </picture>

  <p><strong>The batteries-included Rust web framework.</strong></p>
  <p>Build full-stack apps with authentication, Stripe payments, an ORM, file storage, email and background jobs built in.</p>
  <p>
    <a href="https://zidren.org/docs/installation/">Get started</a> ·
    <a href="https://zidren.org/docs/">Documentation</a> ·
    <a href="examples">Examples</a> ·
    <a href="https://github.com/zidren-lab/zidren/discussions">Discussions</a>
  </p>

<!-- prettier-ignore-start -->

[![Version](https://img.shields.io/badge/version-0.4.8-ff5714?style=flat-square)](https://github.com/zidren-lab/zidren/blob/main/Cargo.toml)
[![CI](https://github.com/zidren-lab/zidren/actions/workflows/ci.yml/badge.svg)](https://github.com/zidren-lab/zidren/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-2024-343434?style=flat-square&logo=rust)](https://rustup.rs/)
[![License](https://img.shields.io/badge/license-MIT-25835b?style=flat-square)](https://github.com/zidren-lab/zidren/blob/main/LICENSE)

<!-- prettier-ignore-end -->

</div>

## Try a working app

Install [Rust and Cargo](https://rustup.rs/) to build applications. For [releases with CLI binaries](https://github.com/zidren-lab/zidren/releases), install the prebuilt CLI into Cargo's bin directory on Linux or macOS with

```sh
curl -fsSL https://zidren.org/install.sh | sh
```

On Windows x64, run this in PowerShell

```powershell
irm https://zidren.org/install.ps1 | iex
```

Run `zidren upgrade --cli --check` to check GitHub Releases and `zidren upgrade --cli` to install a newer binary. See [CLI and project upgrades](docs/README.md#upgrade-a-project).

Start with the Studio template. It includes a task manager, user accounts, a JSON API and SQLite migrations.

```sh
zidren --version
zidren new my-app --template studio
cd my-app
zidren dev
```

Open [localhost:3000](http://127.0.0.1:3000/) and choose **Try the live demo**. Add a task, then open [the tasks API](http://127.0.0.1:3000/api/tasks?status=open) in the same browser to see the JSON for your workspace. The first Rust build can take a few minutes.

[![Studio demo showing a guest adding a task, marking it complete and filtering completed tasks](brand/studio.gif)](examples/studio)

Prefer a blank project? Run `zidren new my-site` for the minimal template.

## What's included

| Feature | What you can build |
| --- | --- |
| [Authentication](docs/auth.md) | Sign in with email, social providers or passkeys. Add two-factor authentication and manage sessions. |
| [Payments](docs/payments.md) | Accept one-time payments and subscriptions with Stripe Checkout, open the billing portal and verify webhooks. |
| [Database and ORM](docs/orm.md) | Use Rust models, relations, transactions and migrations with SQLite, PostgreSQL, MySQL or MariaDB. |
| [File storage](docs/storage.md) | Keep uploads private, resize images and issue temporary links with local storage, S3, R2 or MinIO. |
| [Background jobs](docs/jobs.md) | Queue work, retry failed jobs and [schedule recurring tasks](docs/scheduler.md). |
| [Email](docs/mail.md) | Write email templates in `.zidren`, preview messages locally and send through SMTP. |
| [Realtime](examples/realtime) | Build two-way chat with WebSockets or push updates with server-sent events. |
| [Reactive components](docs/components.md) | Combine markup, state and scoped CSS in one file. Choose server, client or hybrid rendering per page. |
| [Routing and APIs](docs/full-stack.md) | Add nested layouts, form actions, [typed Rust calls](docs/requests.md) and JSON endpoints. |
| [Static sites](docs/deployment.md#static-site-generation) | Publish [Markdown pages](docs/application-tools.md) with [canonical URLs, social previews and sitemaps](docs/components.md#seo-and-social-previews). |

The Studio demo runs locally with SQLite. To use external services such as Stripe or S3, supply your own provider credentials.

## Sign in with a form

Zidren exposes the current session and built-in actions through `auth`. This form signs in an existing user and displays their email.

```svelte
{#if auth.signed_in}
  <p>{auth.session.user.email}</p>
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

See the [accounts example](examples/auth) for registration and recovery. In Studio, follow a task from the [page](examples/studio/app/routes/page.zidren) to its [Rust actions](examples/studio/app/routes/server.rs) and [database migration](examples/studio/database/migrations/001_tasks.sql).

## Build and deploy

- `zidren check` validates the project. Use `zidren test` to run [integration tests](docs/testing.md).
- `zidren build` bundles the server and optimized assets in one executable under `dist/`.
- `zidren build --static` exports sites that don't require a backend to `dist/static/`.
- `zidren deploy --target vercel --init --prebuilt` creates a [GitHub Actions workflow](docs/serverless/vercel.md#deploy-directly-from-github-actions) that builds on GitHub and uploads only the Vercel output.
- `zidren deploy --target vercel --init` configures [Git builds on Vercel](docs/serverless/vercel.md#import-a-git-repository-into-vercel).
- `zidren deploy --target vercel --prebuilt` prepares a [local package](docs/serverless/vercel.md#prebuild-locally-and-reuse-the-rust-backend) with public assets and an optional Rust function.

For a page like `/user/[id]`, [Vercel's Rust adapter](docs/serverless/vercel.md#dynamic-pages) can render new IDs on demand. The prebuilt workflow reuses the cached Rust executable across UI edits. Review [serverless limits](docs/serverless/README.md#what-changes-on-serverless) before choosing a host for an app that uses native services.

Read the [deployment guide](docs/deployment.md) for database migrations and Docker builds.

## Community

Ask questions in [Discussions](https://github.com/zidren-lab/zidren/discussions), [report a bug](https://github.com/zidren-lab/zidren/issues/new/choose) or read the [contribution guide](CONTRIBUTING.md). For more examples, see the [developer documentation](docs/README.md), [editor setup](docs/editors.md) and [browser DevTools](extensions/zidren-devtools/README.md).

Zidren is available under the [MIT License](LICENSE).
