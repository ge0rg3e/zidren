# Components

## Define a component

Save this component as `app/components/Notice.zidren`.

```zidren
<script>
  prop title
</script>

<aside>
  <strong>{title}</strong>
  <slot />
</aside>

<style>
  aside { padding: 1rem; border-left: 4px solid #ff5714 }
</style>
```

## Pass props and children

Use it from any page or component. Component names come from PascalCase filenames and must be unique. Pass each required prop exactly once. Defaults make a prop optional. A slot receives the rendered child content in the caller's scope.

```zidren
<Notice title="Project created">Open your first page.</Notice>
```

## Named slots and fallback content

A component can place its caller's content in several locations. Save this example as `app/components/TaskPanel.zidren`.

```zidren
<section>
  <header>
    <h2><slot name="title">Tasks</slot></h2>
    <slot name="status" />
  </header>
  <slot>No tasks yet.</slot>
  <footer><slot name="actions" /></footer>
</section>
```

In the page, use `slot="status"` on a direct child to place it in the header. Group several children with `<zidren:fragment>` to place them together without adding an HTML wrapper.

```zidren
<script>
  let mut done = false
</script>

<TaskPanel>
  <span slot="status">{#if done}Done{:else}Open{/if}</span>
  <p>Prepare the launch notes</p>
  <zidren:fragment slot="actions">
    <button disabled={done} onclick={() => done = true}>Complete</button>
    <button disabled={!done} onclick={() => done = false}>Reopen</button>
  </zidren:fragment>
</TaskPanel>
```

The heading uses the fallback **Tasks**. The paragraph fills the unnamed slot. With `<TaskPanel />`, the body displays **No tasks yet.** The status and actions slots render nothing.

- Content supplied by the page keeps the page's variables, handlers and scoped styles. Fallback content runs in the component's scope only when that slot is missing.
- Put `slot="..."` on a direct child element or component. Put conditionals and loops inside a fragment. An explicitly empty fragment suppresses the fallback. Indentation between named children leaves the unnamed slot empty.
- Use a static name starting with a letter, followed by letters, digits, underscores or hyphens. Omit the name for the default slot. Each call can fill a given named slot once. `zidren check` reports unknown and duplicate names.
- If a child component declares a prop called `slot`, that prop takes precedence. Wrap the child in a named fragment to place it in a slot.

Try **Notifications** in the [Playground](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/ui/page.zidren) at `/ui`. Run `zidren ui add Panel` for the styled [Panel component](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Panel.zidren). The language server lists named slots on hover. In VS Code, use `zslot` and `zfragment` to insert the two sides of a named slot.

## Prop defaults and shorthand

Give a prop a default expression to make it optional. Save this example as `app/components/Field.zidren`, or run `zidren ui add Field` to get a styled version.

```zidren
<script>
  prop name
  prop label
  prop placeholder = label
</script>

<label>{label}<input {name} {placeholder} /></label>
```

In the calling page, `{label}` is shorthand for `label={label}`. The same syntax works for ordinary HTML attributes. Use the full form when the names differ or the value is an expression.

```zidren
<script>
  let mut label = "Workspace"
</script>

<label>Field label <input bind:value={label} /></label>
<Field name="team" {label} />
<Field name="project" label="Project" placeholder="Launch site" />
```

Changing the label updates the first placeholder in hybrid and client modes. The second keeps its explicit value. In server mode both fields render with their initial values.

Zidren evaluates a default only when the caller omits that prop. A default can read earlier props and bindings in the component. Explicit values such as `false`, `0` and `""` override the default. A bare boolean prop like `<Switch name="weekly" label="Weekly summary" checked />` passes `true`. Props are read-only by default.

Try the [Playground demo](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/routes/ui/page.zidren) at `/ui`. In VS Code, type `zprop` to insert a prop with a default.

## Two-way component bindings

Declare `prop mut` for a value the component can change. For example, save this as `app/components/NameField.zidren`.

```zidren
<script>
  prop mut value = ""
</script>

<label>Team name <input bind:value /></label>
```

In the page, use `bind:value={team}` to share one variable. Typing updates the greeting. Clicking Clear resets the input immediately.

```zidren
<script>
  let mut team = "Studio"
</script>

<NameField bind:value={team} />
<p>Hello, {team}!</p>
<button disabled={team.is_empty()} onclick={() => team = ""}>Clear</button>
```

| How you call the component | Where edits go |
| --- | --- |
| `<NameField bind:value={team} />` | Both the caller and the component read and write `team`. |
| `<NameField bind:value />` | Shorthand for `bind:value={value}` when the caller has a mutable variable named `value`. |
| `<NameField value={team} />` | Each instance starts with a copy of `team` and keeps its edits locally. Later changes to `team` leave the draft alone. |
| `<NameField />` | The instance starts with its own default. A declaration without a default requires a value or binding. |

Bind to a single `let mut` or `prop mut` name. A wrapper component can forward the binding through multiple levels. Regular `prop` values still follow changes from the caller in one direction. Use only one spelling per prop on a component.

The same shorthand works on form controls, including `<input type="checkbox" bind:checked />`. Server rendering supplies initial values. Live updates require hybrid or client rendering. Binding a value does not save it to a database.

Run `zidren ui add Field Switch` for [Field](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Field.zidren) and [Switch](https://github.com/zidren-lab/zidren/tree/main/examples/playground/app/components/Switch.zidren) with two-way bindings. The command preserves existing files. If you already copied the components, update their declarations and inputs using the linked examples. VS Code offers `zbind` for a mutable prop.

## Error boundaries

Wrap a component in `{#boundary}` when the surrounding page should remain usable if that component fails. For example, a product page can still show the price and checkout button if the recommendations fail to render.

```html
{#boundary}
  <Recommendations items={data.items} />
{:catch}
  <p>Recommendations are unavailable.</p>
{/boundary}
```

Zidren discards partial markup and bindings from a failed render. If the fallback also fails, the error reaches the enclosing boundary or the [page error handler](/docs/routing.md#custom-error-pages).

On interactive pages, a failing reactive binding or template event handler can also trigger the fallback. The browser receives a static snapshot of the fallback even when the first render succeeds. Keep it independent of the failing data and safe to send to every visitor. Reload or navigate to retry. Route loader errors, global effects and arbitrary JavaScript errors are outside the boundary.

## Responsive images

Put a still image in `app/images/Cover.jpg`. Zidren creates a component named `Cover`. Choose a unique PascalCase filename so it does not collide with another image or component.

```html
<Cover alt="Books on a library shelf" sizes="(max-width: 700px) 100vw, 50vw" />
```

The generated `picture` offers AVIF and WebP variants through `srcset`. The browser uses `sizes` to select a file. Here the image occupies the full viewport width on small screens and half on larger screens. The default is `100vw`. Set the displayed width with CSS. Supply `alt=""` for decorative images.

Zidren applies orientation, preserves aspect ratio and includes intrinsic dimensions. A 900-pixel-wide source produces 320, 640 and 900 pixel variants in each format. Larger images can also use 960, 1280 and 1600 pixel widths. The largest variant is capped at 1920 pixels. Small images are never enlarged.

Use PNG, JPEG or WebP up to 12 megapixels and 8192 pixels per side. All files in `app/images` are processed when the project loads. Keep animations and unchanged files in `public`. For user uploads, see [Resize images](/docs/storage.md#resize-images).

## Islands and deferred JavaScript

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build). In `zidren.toml`, choose server rendering and register each interactive component by name.

```toml
render = "server"

[islands]
Counter = "visible"
```

Create `app/components/Counter.zidren`.

```zidren
<script>
  let mut count = 0
</script>
<button onclick={() => count += 1}>Count {count}</button>
```

Use `<Counter />` in your server page. The HTML arrives with the page. A small module loads the interactive runtime on demand. Each instance has its own state. Choose `visible`, `idle` or `load` for activation. Use independent components without parent bindings, enhanced actions or layout scripts. Hybrid and client pages continue to mount their own component trees. Serve modules over HTTP for local testing.

## UI library

```sh
zidren ui list
zidren ui add Panel Button Switch
```

The CLI copies editable components into your project. See the [UI kit](/docs/ui.md) for all six components, their required props and theme variables.
