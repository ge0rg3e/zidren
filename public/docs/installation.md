# Installation

Install stable Rust, Cargo and your platform's native build tools.

## Install the CLI

```sh
cargo install zidren
```

Run `zidren doctor` to check your setup. If your shell cannot find `zidren`, check that Cargo's bin directory is on your PATH.

## Development build

The new rendering, navigation, realtime, API and CLI tools in this manual require Zidren 0.4.0. Use a source checkout while the release is in development. From the framework repository root, install the CLI with the locked dependencies.

```sh
cargo install --locked --path crates/zidren-cli
zidren preview --help
```

If the preview command is missing, check which executable your shell finds and whether your checkout includes the new tools.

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
