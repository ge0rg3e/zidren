# Installation

Install stable Rust, Cargo and your platform's native build tools to compile Rust applications.

## Install the CLI

For [releases with prebuilt binaries](https://github.com/zidren-lab/zidren/releases), the installer checks SHA-256 and replaces the Zidren executable in Cargo's bin directory. On Linux and macOS (x64 or ARM64), run

```sh
curl -fsSL https://zidren.org/install.sh | sh
```

On Windows x64, open PowerShell and run

```powershell
irm https://zidren.org/install.ps1 | iex
```

To pin a release, set `ZIDREN_VERSION` without the leading `v` before running the installer. Check the release assets for your platform if a download fails.

## Update the CLI

Run `zidren upgrade --cli --check` to check GitHub Releases. Run `zidren upgrade --cli` to install the latest release. The updater uses curl to download the binary and verifies its SHA-256 checksum before replacing the installed executable.

## Verify the installation

```sh
zidren --version
zidren doctor
```

The installer uses `$CARGO_HOME/bin` or `~/.cargo/bin` by default. On Windows the default is `$HOME\.cargo\bin`. Add this directory to your PATH if the command is missing. A failed checksum check leaves the installed executable in place.

The downloaded CLI can generate a site without compiling the CLI itself. Native applications and serverless Rust functions still need a Rust toolchain on the machine that builds them. With [GitHub Actions](/docs/serverless/vercel.md#deploy-directly-from-github-actions) that machine is the runner. See [when Rust recompiles](/docs/serverless/vercel.md#when-rust-recompiles) for the cache rules.

## Development build

For [native realtime bindings](/docs/realtime.md), use the [framework source](https://github.com/zidren-lab/zidren/tree/main) with `examples/realtime/app/routes/socket/api.rs`. From the framework repository root, build the CLI with the locked dependencies.

```sh
cargo build --locked -p zidren --bin zidren
cargo run --locked -p zidren --bin zidren -- doctor
```

If the CLI rejects `websocket()`, check which executable your shell finds and restart the development server after installing the new build.

## Create an app

```sh
zidren new my-app
cd my-app
zidren dev
```

Open [localhost:3000](http://127.0.0.1:3000/). Edit `app/routes/page.zidren` and save. The dev server updates open pages and displays diagnostics in the browser. Restart it after editing Rust or migrations. To use another port, run `zidren dev --port 3100`.

## Try a counter

Replace the contents of `app/routes/page.zidren` with this example. Each click adds one seat and updates the total.

```zidren
<script>
  let mut seats = 3
  let total = derived(seats * 8)
</script>

<button onclick={() => seats += 1}>Add a seat</button>
<p>{seats} seats · ${total} per month</p>
```

## Verify the app

Run `zidren check` in another terminal in the app directory. Visit the page and check that three seats cost 24 and four seats cost 32.

For code completion and diagnostics as you type, [configure your editor](/docs/editors.md).
