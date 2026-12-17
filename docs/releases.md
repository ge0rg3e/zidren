# Publishing Zidren

The package in `crates/zidren-cli` installs the `zidren` executable. The library in `crates/zidren` is published as `zidren-core`. Within this workspace the CLI imports it as `zidren`.

## Verify a release

Use current stable Rust, Git and Python 3.11 or later. Set `workspace.package.version` and the exact internal dependency versions in the root `Cargo.toml` and `crates/zidren-actions/Cargo.toml` together. Refresh and commit `Cargo.lock` with the changes. From the repository root run

```sh
cargo test --workspace --locked
python scripts/release.py
```

The script stages tracked source files in a temporary directory, including the templates and framework code that the compiler embeds. Add new assets to Git before packaging. The script redirects compile-time includes to files inside each package. Cargo checks the dependency versions and compiles the unpacked archives under `target/release-check/package/`. This default command never uploads packages.

Always use the release script for publishing. Packaging directly from individual crate directories omits files that live outside those directories.

## Publish from GitHub Actions

Configure `CARGO_REGISTRY_TOKEN` as a repository secret or a secret in the `crates-io` environment. Give the token permission to publish the workspace packages, including creation of new crates for the first release. If the environment restricts deployments, allow the default branch for manual runs and trusted release tags for automatic runs.

Choose one way to publish each version. Pushing a tag alone leaves the workflow idle.

- **Manual** - Open **Actions > Publish Zidren > Run workflow** and select a trusted branch such as `main`. The workflow publishes the version in the selected commit's `Cargo.toml`. No tag is required.
- **Automatic** - Publish a GitHub Release with a matching tag such as `v0.4.1`. Published pre-releases also trigger the workflow. Saving a draft leaves it idle.

Both paths check out the triggering commit and run the workspace tests. For releases and manual runs on a tag, the release script checks that the tag matches the workspace version before publication. Cargo verifies and publishes the crates in dependency order.

After the registry indexes the release, check `cargo install zidren`, `zidren --version`, `zidren new demo` and `zidren upgrade --cli --check` in a fresh environment.

Published versions are immutable. Resume a partial release from the same package sources and version. The script checks the crates.io index and skips versions already published. Use `python scripts/release.py --dry-run` to preview the remaining uploads without publishing.

When crates.io returns HTTP 429 with a retry time, the script waits until five seconds after that time and checks the index again. It stops if the next retry would be more than two hours after the start of publication. Other errors stop the workflow immediately.
