<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren-dark.svg">
    <img src="https://raw.githubusercontent.com/zidren-lab/zidren/main/brand/zidren.svg" alt="Zidren" width="290">
  </picture>

  <p><strong>A full-stack Rust framework for building reactive web apps.</strong></p>

  <a href="https://github.com/zidren-lab/zidren/blob/main/Cargo.toml"><img alt="Version 0.3.0" src="https://img.shields.io/badge/version-0.3.0-ff5714?style=flat-square"></a>
  <a href="https://rustup.rs/"><img alt="Rust 2024 edition" src="https://img.shields.io/badge/Rust-2024-343434?style=flat-square&amp;logo=rust"></a>
  <a href="https://github.com/zidren-lab/zidren/blob/main/LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-25835b?style=flat-square"></a>

  <p>
    <a href="https://github.com/zidren-lab/zidren/tree/main/docs">Documentation</a> &nbsp;&middot;&nbsp;
    <a href="https://github.com/zidren-lab/zidren/tree/main/examples">Examples</a> &nbsp;&middot;&nbsp;
    <a href="https://github.com/zidren-lab/zidren/tree/main/extensions/zidren-devtools">DevTools</a>
  </p>
</div>

## Features

- **Reactive components** with local state, derived values and scoped CSS.
- **File-based routing** with dynamic URLs and nested layouts.
- **Flexible rendering** with server, client or hybrid mode per page.
- **Rust backend** with typed server calls, forms, JSON APIs and authentication.
- **Built-in tools** for live reload, formatting, testing and deployment.

## Get started

Install [Rust and Cargo](https://rustup.rs/), then install the Zidren CLI from GitHub.

```sh
cargo install --git https://github.com/zidren-lab/zidren.git --locked zidren
```

## Create a project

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

## How Zidren works

- **Routes** follow the directory structure. Add `app/routes/about/page.zidren` to create `/about`.
- **Components** combine markup, reactive state and scoped CSS in one `.zidren` file. In the counter above, changing `count` updates the button text.
- **Rust handlers** live in a neighboring `server.rs`. Use them to load data and handle form submissions.
- **Production builds** bundle the server and assets into a single executable. Run `zidren build` and find it in `dist/`.

Explore the [component guide](docs/components.md), [Rust handlers](docs/full-stack.md) or the [Studio example](examples/studio).
