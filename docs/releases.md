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

Push a Git tag matching the workspace version, for example `v0.3.0`. Pushing the tag alone leaves the workflow idle. Choose one way to publish each version.

- **Manual** - Open **Actions > Publish Zidren > Run workflow** on the default branch. Enter the existing tag in the `tag` field and run the workflow.
- **Automatic** - Publish a GitHub Release for that tag. Published pre-releases also trigger the workflow. Saving a draft leaves it idle.

Both paths check out the tagged code, run the workspace tests and pass the tag to `scripts/release.py --publish`. A mismatched version stops publication. Cargo verifies and publishes the crates in dependency order.

After the registry indexes the release, check `cargo install zidren`, `zidren --version`, `zidren new demo` and `zidren upgrade --cli --check` in a fresh environment.

Published versions are immutable. If a release stops partway through publication, check the registry for the versions already uploaded before retrying.
