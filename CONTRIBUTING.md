# Contributing to Zidren

Start with a small change you can reproduce locally. Corrections to the [guides](docs/README.md), focused examples and regression tests are welcome.

## Find the right place

- Ask usage questions in [Q&A](https://github.com/zidren-lab/zidren/discussions/categories/q-a).
- Discuss larger changes in [Ideas](https://github.com/zidren-lab/zidren/discussions/categories/ideas) before investing in an implementation.
- Search [existing issues](https://github.com/zidren-lab/zidren/issues) and use the [issue forms](https://github.com/zidren-lab/zidren/issues/new/choose) for reproducible bugs or specific proposals.

Keep credentials, cookies, personal data and vulnerability details out of public reports.

## Run a checkout

Fork the repository and clone your fork. Install [stable Rust](https://rustup.rs/) and the native build tools for your platform. From the repository root, run

```sh
git config --local core.hooksPath .githooks
cargo build --locked -p zidren
cargo test --workspace --locked
```

To try your changes in a local app without replacing an installed CLI, put the checkout's `target/debug` directory first on your PATH. In a POSIX shell, run

```sh
PATH="$PWD/target/debug:$PATH"
zidren --version
cd examples/playground
zidren dev
```

Return to the repository root for the following checks. Rebuild the CLI after changing framework code.

## Test your change

Choose the checks that exercise the affected behavior. For a bug fix, include a regression test that fails before the fix.

| Area | Check |
| --- | --- |
| Compiler | `cargo test --locked -p zidren-compiler` |
| Router | `cargo test --locked -p zidren-router` |
| Static export | `cargo test --locked -p zidren-core ssg::` |
| CLI and environment files | `python tests/tools.py` |
| Generated executable | `python tests/standalone_env.py` |

For browser changes, install Playwright in a Python virtual environment and run the Chromium checks.

```sh
python -m pip install playwright
python -m playwright install chromium
python tests/islands.py
```

The [CI workflow](.github/workflows/ci.yml) runs on pushes and pull requests. Some integration tests require disposable databases or Redis. Check the [testing notes](docs/README.md) before running them.

## Open a pull request

Keep each commit focused. Use [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) with a short imperative summary in English, such as `fix(router): decode route parameters once`. See [the commit conventions](AGENTS.md) for accepted types and breaking changes.

Describe the problem, the observable change and the checks you ran. Include a small before-and-after example for API changes or screenshots for visual changes. Update the relevant guide when user-facing behavior changes.
