# Editor support

Zed and VS Code start the same language server automatically. [Install the CLI](/docs/installation.md#install-the-cli) and verify it in the editor terminal.

```sh
zidren --version
zidren lsp --help
```

Use completion, hover and **Go to Definition** without running `zidren dev`.

**Loops** expose the item and index until `{:else}` or `{/each}`. Await bindings belong to their branch.

**HTTP** declarations suggest `get`. Handlers also suggest write methods. For `let quote = server("/api/estimate")`, type `quote.` for typed calls or `quote.data.` for result fields. Save `api.rs` and the template to refresh types.

**VS Code snippets** include `zhttp`, `zresource`, `zawait` and `zclass`. Type `class:` for local bindings.

## Zed

1. Open the Extensions view and choose **Install Dev Extension**.
2. Select the `editors/zed` directory containing `extension.toml`. Zed builds the extension from source. See [Zed's development setup](https://zed.dev/docs/extensions/developing-extensions) for build prerequisites.
3. Open an example folder and a `.zidren` file. The language indicator should read **Zidren**. Reopen the project if it was open during installation and completions are missing.

The extension uses the pinned Svelte Tree-sitter grammar to recognize tags, blocks and interpolations. Zidren supplies its own highlighting, indentation, brackets and outline rules. It uses Rust highlighting for expressions and the script block, and CSS highlighting for styles. The Zidren compiler handles diagnostics. Applications need no Svelte packages.

## VS Code

Build the extension package from the repository root with Node.js and npm installed.

```sh
cd editors/vscode
npm ci
npm test
npm run package
```

In VS Code, run **Extensions: Install from VSIX…** and choose the generated `zidren-*.vsix` in that directory. Open a `.zidren` file and try `zelseif` for a conditional with three branches or `zeachindex` for a numbered list with an empty branch. Other snippets include `zstate`, `zif`, `zeach`, `zhead` and `zform`. Use `zprop` for a default, `zbind` for a mutable prop, `zgroup` for a checkbox group and `zslot` with `zfragment` for named slots.

## Route completions

Start the language server with `zidren lsp`. In a Zidren template, type `href="` to see page paths or `prefetch="` to choose `hover`, `viewport` or `none`. Replace dynamic segments like `[id]` with a concrete value before following the link. See [typed routes](/docs/routing.md#typed-routes-and-link-checks).

## Realtime completions

With the development language server, type `chat.` after declaring `let chat = websocket("/socket")`. The editor suggests `connected`, `loading`, `data`, `error` and `send`. An [SSE binding](/docs/realtime.md#connection-state) offers the four state fields only.

## Try it

Open `app/routes/pricing/page.zidren` in the Playground project.

- Hover over `Plan` to see its props. Use **Go to Definition** on the tag to open the component, or on `company` to jump to its declaration.
- Remove the `rate` attribute from one `Plan` and request completion inside the opening tag. The server suggests the missing prop. Undo the edit.
- Replace `{company}` with `{unknown}` in the heading. The compiler reports the unknown name before you save. Undo to clear the error.

The server finds the nearest `zidren.toml` and reads component signatures recursively under `app/components`. Unsaved changes in open files take precedence. It reports the first compiler error per file and provides symbols for script declarations. Completions include bindings, handlers, components, props, directives, route parameters after `params.` and form fields after `form.`. Use Rust tooling for `server.rs`.

## Other editors

Configure an LSP client with the command `zidren`, a single argument `lsp`, language ID `zidren` and file pattern `*.zidren`. Use standard input and output, full document synchronization and UTF-16 positions. The server accepts local file URIs. The editor supplies syntax coloring separately.
