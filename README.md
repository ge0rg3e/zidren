<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren.svg">
    <img src="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren.svg" alt="Zidren" width="290">
  </picture>

  <p><strong>A full-stack Rust framework for building reactive web apps.</strong></p>

<!-- prettier-ignore-start -->

[![Version](https://img.shields.io/badge/version-0.4.0-ff5714?style=flat-square)](https://github.com/zidren-lab/zidren/blob/main/Cargo.toml)
[![Documentation](https://img.shields.io/badge/docs-guides-4270c5?style=flat-square)](https://zidren-lab.github.io/website/)
[![Rust](https://img.shields.io/badge/Rust-2024-343434?style=flat-square&logo=rust)](https://rustup.rs/)
[![License](https://img.shields.io/badge/license-MIT-25835b?style=flat-square)](https://github.com/zidren-lab/zidren/blob/main/LICENSE)

<!-- prettier-ignore-end -->

</div>

## Features

- [Markdown pages, typed routes, islands and incremental regeneration](docs/application-tools.md)
- [WebSockets, server events and streaming HTML](examples/realtime/app/realtime.rs)

- Single-file `.zidren` components with reactive state, derived values and scoped CSS
- File-based routing with nested layouts and dynamic URLs
- Server, client or hybrid rendering for each page
- [Typed Rust calls](docs/requests.md), form actions and JSON APIs
- [**Authentication**](docs/auth.md) with GitHub, Google, Discord, GitLab, LinkedIn, Slack and Dropbox
- [**Payments**](docs/payments.md) with Stripe
- [Database access](docs/orm.md) with SQLite, PostgreSQL, MySQL or MariaDB
- [Background jobs](docs/jobs.md), [scheduled tasks](docs/scheduler.md) and [file storage](docs/storage.md)
- Live reload, automatic formatting and [integration tests](docs/testing.md)
- [Static site generation](docs/deployment.md#static-site-generation) with `zidren build --static`
- [Native SEO](docs/components.md#seo-and-social-previews) with canonical links, social previews, sitemaps and robots.txt
- [Deployment](docs/deployment.md) as a standalone executable or Docker image

## Documentation

- [User guide](https://zidren-lab.github.io/website/)
- [Components and routing](docs/components.md)
- [Rust handlers and APIs](docs/full-stack.md)
- [Editor setup](docs/editors.md) and [browser DevTools](extensions/zidren-devtools/README.md)

## Get started

Install [Rust and Cargo](https://rustup.rs/), then install the Zidren CLI.

```sh
cargo install zidren
```

## Example

Create a project and start the development server.

```sh
zidren new my-app
cd my-app
zidren dev
```

Open [localhost:3000](http://127.0.0.1:3000/). Replace the contents of `app/routes/page.zidren` with this counter and save. The page updates automatically.

```svelte
<script>
  let mut count = 0
</script>

<button onclick={() => count += 1}>Clicks: {count}</button>
```

### How it works

The file `app/routes/page.zidren` defines the home page. Clicking the button changes `count`, and Zidren updates the text in place. Add `app/routes/about/page.zidren` to create `/about`.

For server-side logic, put a `server.rs` next to the page to load data or handle a form. Run `zidren build` to bundle the server and assets into one executable in `dist/`.

### More examples

- [Interactive components and navigation](examples/playground)
- [Server, client and hybrid rendering](examples/rendering)
- [Task manager with accounts and SQLite](examples/studio)
- [Stripe Checkout and subscription management](examples/billing)
- [Search and filtering](examples/catalog)
- [Background jobs and retries](examples/jobs)

Browse [all examples](https://github.com/zidren-lab/zidren/tree/main/examples).

## License

Zidren is licensed under the [MIT License](https://github.com/zidren-lab/zidren/blob/main/LICENSE).
