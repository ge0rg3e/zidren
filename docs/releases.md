# Publishing Zidren

## Verify a release

Use stable Rust and Git. Set `workspace.package.version` and the internal dependency versions together, refresh `Cargo.lock` and commit the changes. Run these checks from the repository root.

```sh
cargo test --workspace --locked
cargo build --locked --release -p zidren --bin zidren
```

Check that the version printed by the executable matches the intended tag. The CLI bundles Zidren's runtime sources for generated projects. Run `cargo metadata --format-version 1` in a Rust export and verify that Zidren dependencies resolve to local paths. Third-party dependencies still need registry access or a populated Cargo cache.

## CLI binaries

Publish a GitHub Release with a stable tag in the form `vX.Y.Z`. The **Release CLI binaries** workflow builds the tagged source for Linux x64 and ARM64, macOS Intel and Apple Silicon, and Windows x64. Each runner checks the executable version. The publish job attaches five binaries and five SHA-256 files to the release.

Keep the previous release marked as latest while the workflow runs. This keeps the installer and `zidren upgrade --cli` pointed at a complete set of downloads. After pushing the tested commit, prepare the release with GitHub CLI. Set `TAG` to the new version and provide the release notes in `release.md`.

```sh
gh release create "$TAG" --target "$(git rev-parse HEAD)" --title "Zidren $TAG" --notes-file release.md --latest=false
```

Wait for the publish job, check the ten assets and verify the downloads against their checksums. Then run `gh release edit "$TAG" --latest`. Test `zidren upgrade --cli` in an isolated installation of the previous release and check `zidren --version`.

To build assets for an existing release, select **Actions → Release CLI binaries → Run workflow** on the default branch and enter the exact tag. The workflow leaves existing assets in place. It does not publish Cargo packages.

## Verify the downloads

Check all ten assets before selecting the release in the deploy action. Set `ZIDREN_VERSION` to the version without the leading `v` and run the [platform installer](../README.md#try-a-working-app) in a clean environment. Verify `zidren --version`, `zidren doctor` and `zidren new demo`.
