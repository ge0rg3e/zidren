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

Use unique PascalCase filenames. Pass each required prop once. Slot content uses the caller’s scope.

```zidren
<Notice title="Project created">Open your first page.</Notice>
```

## Named slots and fallback content

Save `app/components/TaskPanel.zidren`.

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

Assign `slot="status"` to a direct child. Group siblings, loops or conditionals in `<zidren:fragment>` without adding HTML.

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

The paragraph fills the default slot. Missing slots use the component’s fallback. An empty fragment suppresses it.

Fill each named slot once. Static names start with a letter and allow letters, digits, underscores and hyphens. `zidren check` flags unknown or duplicate names.

If a child declares a `slot` prop, put the slot name on a wrapping fragment.

## Prop defaults and shorthand

Give optional props defaults in `app/components/Field.zidren`.

```zidren
<script>
  prop name
  prop label
  prop placeholder = label
</script>

<label>{label}<input {name} {placeholder} /></label>
```

`{label}` means `label={label}` for props and HTML attributes.

```zidren
<script>
  let mut label = "Workspace"
</script>

<label>Field label <input bind:value={label} /></label>
<Field name="team" {label} />
<Field name="project" label="Project" placeholder="Launch site" />
```

Defaults can read earlier props and bindings. Only omitted props use defaults. Explicit `false`, `0` and `""` override them. Bare boolean props pass `true`.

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

Wrap a component in `{#boundary}` to keep the page usable if rendering fails.

```html
{#boundary}
  <Recommendations items={data.items} />
{:catch}
  <p>Recommendations are unavailable.</p>
{/boundary}
```

Interactive boundaries also catch template event and binding errors. If the fallback fails, the enclosing boundary or [page error handler](/docs/routing.md#custom-error-pages) takes over.

Keep fallback content public and independent of failing data. Interactive pages send a static snapshot even on success. Reload or navigate to retry. Loader errors, global effects and arbitrary JavaScript errors bypass boundaries.

## Responsive images

Save `app/images/Cover.jpg` to create `<Cover />`. Use a unique PascalCase name.

```html
<Cover alt="Books on a library shelf" sizes="(max-width: 700px) 100vw, 50vw" />
```

Zidren generates AVIF and WebP variants up to 1920px without enlarging the source. It preserves orientation, aspect ratio and intrinsic dimensions. Set `sizes` (default `100vw`) for file selection and CSS for display width. Use `alt=""` for decorative images.

PNG, JPEG and WebP inputs are limited to 12 megapixels and 8192px per side. Keep animations and originals in `public`. See [upload resizing](/docs/storage.md#resize-images).

## Islands and deferred JavaScript

Register interactive components in `zidren.toml`.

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

Use `<Counter />` on a server page. Each instance activates independently on `visible`, `idle` or `load`. Avoid parent bindings, enhanced actions and layout scripts inside islands. Test over HTTP.

## UI library

```sh
zidren ui list
zidren ui add Panel Button Switch
```

The CLI copies editable [UI components](/docs/ui.md) into your project.
