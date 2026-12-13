# Writing a Zidren page

Create `app/routes/people/[name]/page.zidren` and visit `/people/Ada`.

```svelte
<script>
  let name = params.name
  let languages = ["Rust", "Zidren"]
</script>

<main>
  <h1>Hello, {name}</h1>
  {#if name == "Ada"}
    <ul>
      {#each languages as language}
        <li>{language}</li>
      {/each}
    </ul>
  {:else}
    <a href="/people/Ada">Meet Ada</a>
  {/if}
</main>

<style>
  h1 { color: #b63808 }
</style>
```

## Components

Save this component as `app/components/Notice.zidren`.

```svelte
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

Use it from any page or component. Component names come from PascalCase filenames and must be unique. Pass every declared prop exactly once. A slot receives the rendered child content in the caller's scope.

```svelte
<Notice title="Project created">Open your first page.</Notice>
```

## Language in 0.2

- An optional leading `<script>` accepts one `let name = expression` or `prop name` per line. A trailing semicolon is optional. Line comments start with `//`.
- Expressions support double-quoted strings, signed integers, booleans, arrays, local names, `params.name`, parentheses, arithmetic, comparisons, boolean operators and string concatenation. A condition requires a boolean. Iterate arrays with `{#each items as item}`.
- Interpolation escapes text and attributes. Use `href="/people/{name}"` for interpolation and `hidden={false}` for boolean attributes. Encode URL components separately when composing links. Use trusted templates and styles.
- Close tags explicitly except HTML void elements. Use `&lt;` to show a literal opening angle bracket in text.
- An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.
- The server evaluates the initial state. By default, only templates with interactive state, handlers or action forms need generated browser code.

## Styles across routes

Zidren collects the CSS of the current route, its layouts and every component they reference, including nested components, slots and conditional branches. Each template contributes its rules once. This works the same way in development and production. A form action can reveal another branch without downloading more CSS.

A `:global(...)` selector can affect the whole document while its template is in use. Put application-wide rules in `app/routes/layout.zidren`. The custom `404.zidren` and `500.zidren` pages use their own CSS and the root layout.

## Client state

```svelte
<script>
  let mut count = 0
  let doubled = derived(count * 2)
  let mut label = "Total"
  fn increment() {
    count += 1
  }
</script>

<input aria-label="Label" bind:value={label} />
<button onclick={increment}>Add</button>
<button disabled={count == 0} onclick={() => count = 0}>Reset</button>
<p>{label}: {doubled}</p>
```

Each component instance owns its mutable state. A change updates expressions that read the changed binding, including through derived values. Assignments in the same handler run in order and the browser applies their UI changes together. For a condition like `enabled && ready`, changing `ready` has no effect while `enabled` is false.

A handler can assign values to mutable names, including compound assignments. Named functions take no arguments. Supported event attributes are `onclick`, `ondblclick`, `oninput`, `onchange`, `onfocus` and `onblur`. This is a restricted expression language. It does not execute arbitrary JavaScript or Rust.

Bind `value` to a string or integer and `checked` to a boolean. Keep reactive arithmetic within the safe integer range of JavaScript. Arrays for `{#each}` must be immutable. For client-side filtering, bind `hidden` on each row to a reactive expression. Both branches of reactive conditions are present in the browser. Always decide what a user may access in the server handler.

See [the calculator](../examples/playground/app/components/Plan.zidren) and [Rust handlers](full-stack.md) for examples.

## Client-side navigation

Add this line to `zidren.toml`, restart `zidren dev` and load the page once. For deployment, rebuild with `zidren build`.

```toml
navigation = true
```

Use regular links in a component.

```svelte
<a href="/projects/42">Open project</a>
<a href="/projects/42" data-reload>Open with a full page load</a>
```

A direct visit still renders the full HTML document. With JavaScript enabled, ordinary same-origin clicks request the next route from the server. It runs the loader with the current session and returns markup, bindings and the stylesheet reference. The frontend waits for new styles, replaces the body and starts the new route with fresh state. This also resets layout state and unsaved form fields. Keep persistent data on the server.

The browser restores scroll positions on Back and Forward. History visits request fresh content. Only the latest navigation can update the page, and pending form actions finish before the next loader runs. The document root has `aria-busy="true"` while waiting. The runtime moves focus to the fragment target or main content.

Links with `data-reload`, `download`, `rel="external"`, a different target, or a filename extension use native navigation. Same-page anchors, modified clicks and external links retain normal browser behavior. If the server cannot supply a navigation response, the browser opens the URL normally. Set `navigation = false` or remove the setting to keep native navigation everywhere.

## Routing

| File under app/routes | Behavior |
| --- | --- |
| `page.zidren` | Home page |
| `people/new/page.zidren` | Static path with precedence over a parameter |
| `people/[name]/page.zidren` | Dynamic path with a decoded string in `params.name` |
| `layout.zidren` | Outer layout. Place `<slot />` where child content belongs |
| `people/layout.zidren` | Wraps pages under people inside the outer layout |
| `404.zidren` | Unmatched requests |
| `500.zidren` | Rendering failures in production |

Public files take precedence over dynamic routes. Duplicate patterns and static URL collisions fail compilation. Pages support GET and HEAD. Routes with an action handler also support form POSTs. The root layout also wraps error pages.

Run `zidren check` to validate templates, references and route patterns. Value-dependent failures such as division by zero occur when the route renders. In development the browser shows the diagnostic. In production the error is logged and a generic or custom error page is returned.
