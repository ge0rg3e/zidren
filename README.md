<picture>
  <source media="(prefers-color-scheme: dark)" srcset="brand/zidren-dark.svg">
  <img src="brand/zidren.svg" alt="Zidren" width="270">
</picture>

# Zidren 0.1.0

A Rust framework for server-rendered pages. Write markup, expressions and scoped CSS in `.zidren` files. Build one executable containing the HTTP server, page templates and public assets. The starter needs no Node.js or client JavaScript.

## Try it locally

Install stable Rust with Cargo and a native linker. From this checkout run

```sh
cargo install --locked --path crates/zidren-cli
zidren doctor
cd examples/playground
zidren dev
```

Open [localhost:3000](http://127.0.0.1:3000/). Edit `app/routes/page.zidren`, save and refresh. The dev server recompiles templates and displays diagnostics in the browser. Use `zidren dev --port 3100` to change the port. Keep the development server local.

## Start a project

```sh
zidren new my-app
cd my-app
zidren check
zidren dev
```

The generated project includes an editable guide and a reusable card component. The CLI creates a fresh directory and refuses to overwrite an existing one. The name and default port live in `zidren.toml`.

## Build and run

Run `zidren build` inside the project. The CLI generates Rust template definitions in `.zidren/build/` and invokes Cargo in release mode. Deploy `dist/zidren-app` (Windows uses `dist/zidren-app.exe`) to a compatible system. Run the binary directly. It defaults to loopback and the configured port. Set `HOST` and `PORT` in the environment to override them.

Treat `public/` as public. Every regular file there is included in the executable and served at its relative URL.

## Documentation

- [Component syntax, routing and limitations](docs/components.md)
- [Starter project](examples/playground)
- [Brand assets](brand/preview.html)

## Verify the workspace

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

After installing the current CLI, run `python tests/smoke.py` with Python 3 to create a disposable app, test recompilation, build a release binary and compare development and production responses. This test needs a working Rust toolchain.
