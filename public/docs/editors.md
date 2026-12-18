# Editor support

Zed and VS Code use the same Rust language server. [Install the CLI](/docs/installation.md#install-the-cli), then check that the editor's terminal can find the command.

```sh
zidren --version
zidren lsp --help
```

The editor starts the server automatically. You can edit a component without running `zidren dev`.

Inside `{#each items as item, i}`, completion suggests both `item` and `i`. Hover over either name or use **Go to Definition** to find its declaration. These names leave scope at `{:else}` or `{/each}`.

Type `http("api").` in a declaration to complete `get`. In an event handler the editor also suggests `post`, `put`, `patch` and `delete`. For a named client such as `let api = http("api/preview")`, type `api.` to see methods and request state. The VS Code snippet `zhttp` creates a client.

Type `people.` after declaring a resource named `people` to see its fields and methods. Inside `{#await}`, use **Go to Definition** on a result or error to locate its branch. The VS Code snippets `zresource` and `zawait` insert a reactive GET and a response block.

With `let quote = server("/api/estimate")`, type `quote.` in a click handler. If the local Rust function takes `seats: i64`, selecting `call` inserts `call(seats)`. Declare the `seats` binding first. Hover over `call` to see the expected argument names and types.

Type `quote.data.` to see the fields of the serialized result. Completion also works on `{:then}` bindings and list items from a typed GET. In the Launch team directory, type `person.` inside the loop to see `id`, `name` and `team`. The language server reads saved `api.rs` files. After changing Rust code, save the template to refresh the index if the editor does not watch Rust files.

Type `class:` inside an HTML tag to see local bindings. Choose a boolean binding for a shorthand directive such as `class:active`. In VS Code, `zclass` inserts an explicit class condition.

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

Start the language server from the [development build](/docs/installation.md#development-build). In a Zidren template, type `href="` to see page paths or `prefetch="` to choose `hover`, `viewport` or `none`. Replace dynamic segments like `[id]` with a concrete value before following the link. See [typed routes](/docs/routing.md#typed-routes-and-link-checks).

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
