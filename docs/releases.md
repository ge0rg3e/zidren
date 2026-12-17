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

1. Configure the GitHub environment `crates-io` with a secret named `CARGO_REGISTRY_TOKEN`. Give the token permission to publish the workspace packages, including creation of new crates for the first release. Restrict access to trusted release tags.
2. Push a release tag matching the workspace version, for example `v0.3.0`. The workflow runs the workspace tests and calls `python3 scripts/release.py --publish --tag "$GITHUB_REF_NAME"`. A mismatched tag stops the release. Cargo verifies and publishes the crates in dependency order.
3. After the registry indexes the release, check `cargo install zidren`, `zidren --version`, `zidren new demo` and `zidren upgrade --cli --check` in a fresh environment.

Published versions are immutable. If a release stops partway through publication, check the registry for the versions already uploaded before retrying.
