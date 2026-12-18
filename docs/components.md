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

## Rendering modes

Set `render = "hybrid"` in `zidren.toml` to choose the project default. Override it for a route with one top-level tag in `page.zidren`. Put it after the optional leading script block.

```zidren
<zidren:options render="client" />
```

| Mode | Initial document | Browser behavior |
| --- | --- | --- |
| `hybrid` (default) | Full HTML from Rust | Zidren attaches bindings and handlers to the existing DOM. Static production pages with native navigation need no runtime. |
| `client` | Metadata, styles and a compiled view | The browser evaluates interpolations, builds the page and activates bindings. The body requires JavaScript. |
| `server` | Full HTML from Rust | No Zidren browser runtime. Links and forms use native requests. Local events, reactive state updates and live previews are disabled. |

The choice covers the page and its layouts. Explicit external scripts still run on server pages. Rendering and navigation are separate settings. Client navigation between hybrid and client pages preserves the document. Entering a server page loads a new document.

In all modes Rust handles route matching, loaders, access checks, initial data and template structure such as loops. Client rendering still needs the Zidren server. Only use public values in browser expressions.

## Page metadata

Place one optional `<zidren:head />` in a page or custom error page. Each field is optional. Expressions read the values available at that point in the template.

```zidren
<zidren:head
  title="Installation · Zidren"
  description="Set up the CLI and create your first app."
  markdown="/docs/installation.md"
/>
```

The server escapes these values and writes the title, description and alternate Markdown link into the initial head in every mode. A missing or blank title uses the project name. Use a root-relative Markdown path and provide the file under `public/` or serve it yourself. Navigation and enhanced form responses update the head and remove fields absent from the next page. Local state changes do not recompute metadata.

### SEO and social previews

Set the public deployment URL in `zidren.toml`, including any hosting subdirectory. This enables canonical links, Open Graph metadata and Twitter Cards on normal pages in all rendering modes and static exports.

```toml
[seo]
site_url = "https://example.org/blog"
image = "/share.png"
twitter_card = "summary_large_image"
sitemap = true
robots = true
exclude = ["/account", "/drafts/[slug]"]
```

Only `site_url` is required in this section. Put the default image in `public/share.png`. A page can override the image and Open Graph type. Title and description supply both social previews.

```zidren
<zidren:head
  title="Building a static site"
  description="Publish a Rust site with Zidren."
  image="/static-guide.png"
  type="article"
/>
```

For `/guides/static`, Zidren emits `https://example.org/blog/guides/static/` as the canonical URL and `https://example.org/blog/static-guide.png` as the image. Automatic canonical URLs ignore query strings and end with a slash. Set `canonical="/guides/static/"` on an alias to point to the original page. Both `canonical` and `image` accept absolute HTTP(S) URLs or paths starting with a single slash. The default type is `website`. The card defaults to `summary_large_image` with an image and `summary` otherwise.

Enable `sitemap` to generate `sitemap.xml` from page routes, installed locales and concrete dynamic URLs in `static.paths`. Static exports also include dynamic URLs discovered from rendered links. Add aliases and private pages to `exclude` using exact paths or route templates. Exclusion only affects the sitemap. Enabling `robots` generates a permissive `robots.txt` pointing to the sitemap when present. Existing files in `public/` take precedence. On subdirectory deployments, arrange for the host to serve crawler rules at the domain root. Serving a new URL through [Vercel request-time rendering](serverless/vercel.md#dynamic-pages) does not add it to the generated sitemap.

## External layout scripts

Place trusted JavaScript in `public/site.js` and reference it at the top level of `layout.zidren`.

```zidren
<slot />
<script src="/site.js" type="module" defer></script>
```

Use a static root-relative `src`, optional `type` and optional boolean `defer`. Keep the closing tag and leave the body empty. The compiler recognizes external script tags and attributes regardless of ASCII case. A leading plain `<script>` remains the Zidren language block.

Zidren collects scripts at the end of the document. The innermost layout takes precedence for duplicate URLs. Client-rendered pages load scripts after mounting. A client navigation loads any newly required URL once and keeps existing scripts active across visits. Use delegated event listeners on `document` for elements that may be replaced. For setup that needs the new DOM, call your initializer once when the script loads and register it with `document.addEventListener("zidren:navigate", init)`. Zidren fires this event after each successful in-place page change, including Back and Forward. Reload the document after editing a script.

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

Use it from any page or component. Component names come from PascalCase filenames and must be unique. Pass each required prop exactly once. A slot receives the rendered child content in the caller's scope.

```svelte
<Notice title="Project created">Open your first page.</Notice>
```

### Named slots and fallback content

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

Try **Notifications** in the [Playground](../examples/playground/app/routes/ui/page.zidren) at `/ui`. Run `zidren ui add Panel` for the styled [Panel component](../examples/playground/app/components/Panel.zidren). The language server lists named slots on hover. In VS Code, use `zslot` and `zfragment` to insert the two sides of a named slot.

### Prop defaults and shorthand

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

Try the [Playground demo](../examples/playground/app/routes/ui/page.zidren) at `/ui`. In VS Code, type `zprop` to insert a prop with a default.

### Two-way component bindings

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

Run `zidren ui add Field Switch` for [Field](../examples/playground/app/components/Field.zidren) and [Switch](../examples/playground/app/components/Switch.zidren) with two-way bindings. The command preserves existing files. If you already copied the components, update their declarations and inputs using the linked examples. VS Code offers `zbind` for a mutable prop.

## Template language

- An optional leading `<script>` accepts one `let` or `prop` declaration per line. Both support `mut`. A trailing semicolon is optional. Line comments start with `//`.
- Expressions support double-quoted strings, signed integers, booleans, arrays, local names, `params.name`, parentheses, arithmetic, comparisons, boolean operators and string concatenation. A condition requires a boolean. Iterate arrays with `{#each items as item}`.
- Interpolation escapes text and attributes. Use `href="/people/{name}"` for interpolation and `hidden={false}` for boolean attributes. Encode URL components separately when composing links. Use trusted templates and styles.
- Close tags explicitly except HTML void elements. Use `&lt;` to show a literal opening angle bracket in text.
- An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.
- The server evaluates the initial state. By default, only templates with interactive state, handlers or action forms need generated browser code.

## Conditional classes

Use `class:name={condition}` on an HTML element to add a CSS class when a boolean expression is true. When the binding and the class have the same name, `class:active` is shorthand for `class:active={active}`.

```zidren
<script>
  let mut active = false
</script>

<button class="filter" class:active class:is-idle={!active}
        aria-pressed={active} onclick={() => active = !active}>
  Favorites
</button>

<style>
  .filter { padding: .6rem 1rem; border: 0; border-radius: .5rem }
  .active { background: #5535be; color: white }
  .is-idle { background: #f1eefe; color: #5535be }
</style>
```

Zidren keeps the base `class` value first and appends enabled classes in source order. Each name appears once. A false directive leaves a matching base class intact. Use an explicit condition for hyphenated names like `is-idle`. Pass a boolean prop to apply a directive inside a component.

Server rendering evaluates classes on each request. In hybrid and client modes, changing the binding also updates the element in place. Use the same binding for `aria-pressed` to expose the button state to assistive technology.

## Styles across routes

Zidren collects the CSS of the current route, its layouts and every component they reference, including nested components, slots and conditional branches. Each template contributes its rules once. This works the same way in development and production. A form action can reveal another branch without downloading more CSS.

A `:global(...)` selector can affect the whole document while its template is in use. Put application-wide rules in `app/routes/layout.zidren`. The custom `404.zidren` and `500.zidren` pages use their own CSS and the root layout.

## Inline global CSS

Put shared rules or compiled Tailwind CSS in `app/global.css`. Zidren inserts this CSS before the route's scoped rules in a single `<style>` block in the document head. Remove any stylesheet link for the same file. Each page carries the CSS, so the browser can render it without a separate stylesheet request.

Use root-relative URLs such as `url(/inter.woff2)` for assets in `public/`. Relative URLs in inline styles resolve against the page URL. Run your own CSS generator first if you use Tailwind directives. Zidren expects finished CSS and minifies it for production.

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

A handler can assign values to mutable names, including compound assignments. Named functions take no arguments. Supported event attributes are `onclick`, `ondblclick`, `oninput`, `onchange`, `onfocus`, `onblur`, `onreset`, `onsubmit`, `ontoggle`, `onkeydown` and `onkeyup`. The binding updates before the control's `oninput` or `ontoggle` handler reads it. This is a restricted expression language. It does not execute arbitrary JavaScript or Rust.

Bind `value` to a string or integer and `checked` to a boolean. Keep reactive arithmetic within the safe integer range of JavaScript. Use [mutable lists and shared state](launch.md) to add, remove and reorder rows. For client-side filtering, bind `hidden` on each row to a reactive expression. Both branches of reactive conditions are present in the browser. Always decide what a user may access in the server handler.

See [the calculator](../examples/playground/app/components/Plan.zidren) and [Rust handlers](full-stack.md) for examples.

## Conditional branches

Use `{:else if}` to check another condition in the same block. The first true condition wins. Finish with one optional `{:else}` for the remaining cases and close the block with `{/if}`.

```zidren
<script>
  let mut seats = 1
</script>

<label>Seats <input type="number" min="1" bind:value={seats} /></label>
{#if seats < 1}
  <p>Choose at least one seat.</p>
{:else if seats == 1}
  <p>Individual plan</p>
{:else if seats <= 10}
  <p>Team plan</p>
{:else}
  <p>Business plan</p>
{/if}
```

In hybrid and client modes, changing the seat count updates the visible branch without a request. Reactive branches can all be present in the browser. Check permissions on the server before sending private data. In server mode, Zidren renders the selected branch on each request.

## Live text search

Bind a search field to local state and hide rows that do not match. This example starts with the URL value from `?q=rust`. Typing filters the loaded list without a request or a page reload.

```zidren
<script>
  let languages = ["Rust", "TypeScript", "Python"]
  let mut search = query.q
  let term = derived(search.trim().to_lowercase())
</script>

<label>Search languages <input type="search" bind:value={search} /></label>
<button disabled={search.is_empty()} onclick={() => search = ""}>Clear</button>
<ul>
  {#each languages as language}
    <li hidden={!language.to_lowercase().contains(term)}>{language}</li>
  {/each}
</ul>
```

Text methods work in server, hybrid and client templates. Live updates require hybrid or client rendering. Matching is literal and case-sensitive. Lowercase both sides to ignore case. An empty search matches every row.

| Expression | Result |
| --- | --- |
| `text.trim()` | Text without leading or trailing Unicode whitespace |
| `text.to_lowercase()`, `text.to_uppercase()` | Text converted to lowercase or uppercase |
| `text.is_empty()` | True for an empty string. Use `text.trim().is_empty()` to include whitespace-only input |
| `text.contains(term)` | True if the text contains the substring |
| `text.starts_with(term)`, `text.ends_with(term)` | True for a matching prefix or suffix |

The compiler checks method names and argument counts. A hidden row remains in the browser, so filter private records on the server before rendering the list.

## List and text methods

| Expression | Result |
| --- | --- |
| `items.len()` | Number of items |
| `items.is_empty()` | True for an empty list |
| `items.contains(value)` | Exact membership for strings, integers or booleans. The number `2` and the string `"2"` are distinct. |
| `items.join(", ")` | Combine scalar items with a text separator |
| `text.split(",")` | Split on a literal separator and keep empty fields |
| `text.len()`, `text.split("")` | Count Unicode scalar values or return them as a list |

These methods work in initial renders and reactive expressions. For example, `"one,two".split(",").join(" + ")` returns `"one + two"`. A single emoji can contain several Unicode scalar values.

## Keyboard shortcuts and event modifiers

Use a key after `:` to match a specific key. Append modifiers with `|`. This example previews text locally when you submit the form or press Ctrl+Enter. Escape clears the editor.

```zidren
<script>
  let mut draft = ""
  let mut preview = ""
  fn apply() { preview = draft.trim() }
</script>
<form onsubmit|preventDefault={apply}>
  <textarea aria-label="Draft" bind:value={draft}
    onkeydown:Enter|ctrl|exact|preventDefault={apply}
    onkeyup:Escape={() => draft = ""}></textarea>
  <button>Preview</button>
</form>
<output>{preview}</output>
```

| Modifier | Effect |
| --- | --- |
| `preventDefault` | Cancel a matching browser action, such as a newline or form submission. |
| `stopPropagation` | Keep a matching event from bubbling to ancestors. |
| `self` | Handle events originating on this element only. |
| `once` | Remove the handler after its first match. |
| `ctrl`, `alt`, `shift`, `meta` | Require the specified keyboard modifiers. Use `meta` for Command on macOS. |
| `exact` | Reject extra keyboard modifiers. Use it alone to require none. |
| `noRepeat` | Ignore repeated key presses while the key is held down. |

Key filters accept a single ASCII letter (case insensitive), a digit, or `Enter`, `Escape`, `Tab`, `Space`, `Backspace`, `Delete`, `Insert`, `Home`, `End`, `PageUp`, `PageDown`, `ArrowUp`, `ArrowDown`, `ArrowLeft` or `ArrowRight`. Filtered keyboard handlers ignore events during text composition. Unmatched events keep their native behavior.

These handlers run in hybrid and client modes. Keep a working native form action for submissions that need to reach a server without scripting. Using `onsubmit|preventDefault` also cancels Zidren's enhanced submission.

## Radio buttons and checkbox groups

Use `bind:group` on radio inputs to select one value. On checkboxes it manages a list. A selection made in a child component can update a parent's list through a [mutable prop](#two-way-component-bindings).

```zidren
<script>
  let mut days = 7
  let mut topics = ["News"]
</script>

<label><input type="radio" name="days" value={1} bind:group={days} /> Daily</label>
<label><input type="radio" name="days" value={7} bind:group={days} /> Weekly</label>
{#each ["News", "Tips", "Events"] as topic}
  <label><input type="checkbox" name="topic" value={topic} bind:group={topics} /> {topic}</label>
{/each}
<p>Every {days} days · {topics.len()} selected · {topics.join(", ")}</p>
<button type="button" disabled={topics.is_empty()} onclick={() => topics = []}>Clear</button>
```

Give each option a distinct value and use the same HTML `name` within a group. Use a different name for each independent radio group in a form. Specify the input type literally. The value can be a string, integer or boolean expression. `bind:group` controls the checked state, so leave off `checked`, `bind:checked` and `bind:value`.

The checkbox list appends new selections in click order. Native forms submit checked controls in document order as strings. Read repeated values in a GET request with `query_all.topic`. Server rendering sets the initial checked attributes even without scripting. Use hybrid or client mode for live summaries and programmatic updates.

## Selects, text areas and reset

Try the [digest builder](../examples/playground/app/routes/preferences/page.zidren) at `/preferences` in the Playground. The preview runs locally and sends no email.

```zidren
<script>
  let mut note = "Team news"
  let mut audience = ["Team"]
  let mut open = false
</script>
<form onreset={() => open = false}>
  <label>Intro <textarea name="note" bind:value={note}></textarea></label>
  <details bind:open>
    <summary>Recipients</summary>
    <select aria-label="Audience" multiple name="audience" bind:value={audience}>
      <option value="Team">Team members</option>
      <option value="Leads">Team leads</option>
    </select>
  </details>
  <p>{note} · {audience.join(", ")}</p>
  <button type="reset">Restore defaults</button>
</form>
```

Use a string or integer for a single select and a list of strings for a multiple select. Declare `multiple` statically. User selections in a multiple select follow option order. Use explicit option values when the label differs from the submitted text. Leave the body of a bound textarea empty. Zidren renders the initial text and selected options in server HTML.

In hybrid and client modes a native reset restores the initial values of the form's bound controls, including groups. Cancelling the reset keeps the edits. Use `onreset` for other state such as the open panel above. A `<details>` element exposes its expanded state through `bind:open` and emits `ontoggle` when it changes.

Use `<input type="checkbox" bind:checked={approved} bind:indeterminate={mixed} />` with two mutable booleans for a mixed checkbox. The browser clears the mixed state on user input. Only the checked state affects submission. The mixed appearance needs the browser runtime.

## Row numbers and empty lists

Use the optional second binding in `{#each}` for the zero-based position of a row. Add `{:else}` to render a message once when the list is empty. Try this page with `?tag=Rust&tag=Zidren`, then remove the query string.

```zidren
{#each query_all.tag as tag, i}
  <p>{i + 1}. {tag}</p>
{:else}
  <p>No tags yet.</p>
{/each}
```

In a keyed list, use `{#each data.members as member, i (member.id)}`. The ID preserves row state when members move. The index follows the current order. Nested lists start counting at zero again. The empty branch can use outer bindings, including those from a parent loop. The current item and index exist only in the key and row body.

Zidren checks the source list on each render, including after a server action. Hiding every row with a local search leaves the list populated. Use a separate message for a search with no matches.

## Keyed lists

When a server action can insert, remove or reorder records, give each row a stable key. The Studio example uses the database ID so each task keeps its own draft title when completing a task moves it down the list.

```zidren
{#each data.tasks as task (task.id)}
  <article>
    <span>{task.title}</span>
    <TaskEditor id={task.id} title={task.title} form={form} />
  </article>
{/each}
```

Use an immutable string or integer unique within the current list. Keys can repeat in separate lists or under different keyed parents. Duplicate keys in one list cause a render error. Keys appear in the browser, so choose public values.

On in-place updates, Zidren matches the row's elements and child component state by key. Removing a row discards its state. Changing the key starts a fresh row. Navigation, session changes and full reloads reset local state. Plain `{#each items as item}` uses positional matching.

In Studio, open **Task options**, edit the title, close the panel and check the task. Reopen its options to see the draft. **Undo** restores the saved title and **Save** writes it to SQLite. See the [editor component](../examples/studio/app/components/TaskEditor.zidren).

## Client-side navigation

Zidren uses native View Transitions in supporting browsers for client navigation and same-origin document loads, including static pages. The default transition respects reduced motion. Define `@view-transition` in your stylesheet to control document transitions. Client navigation keeps identical inline styles in place.

On full loads, Zidren preloads the first local WOFF2 font referenced by a root-relative URL in `@font-face`. Portable static builds with `relative_links = true` skip this hint so fonts can load from disk. The development and production servers use ETags to revalidate unchanged fonts and images.

Client navigation is enabled by default on hybrid and client pages. Use regular links in a component. Add `data-reload` when a link should load a new document.

```svelte
<a href="/projects/42">Open project</a>
<a href="/projects/42" data-reload>Open with a full page load</a>
```

A direct visit uses the selected rendering mode. With JavaScript enabled, ordinary same-origin clicks request the next route from the server. It runs the loader with the current session and returns markup or a compiled view, metadata, bindings and the stylesheet reference. The frontend waits for new styles, replaces the body and starts the new route with fresh state. This also resets layout state and unsaved form fields. Keep persistent data on the server.

The browser restores scroll positions on Back and Forward. History visits request fresh content. Only the latest navigation can update the page, and pending form actions finish before the next loader runs. The document root has `aria-busy="true"` while waiting. The runtime moves focus to the fragment target or main content.

Links with `data-reload`, `download`, `rel="external"`, a different target, or a filename extension use native navigation. Same-page anchors, modified clicks and external links retain normal browser behavior. If the server cannot supply a navigation response, the browser opens the URL normally. To use native navigation throughout the project, add this line to `zidren.toml` and rebuild for deployment.

```toml
navigation = false
```

This leaves reactive bindings and enhanced POST actions enabled. Remove the setting to restore client navigation.

Keep a shared stylesheet as a top-level `<link rel="stylesheet" href="/site.css" />` in the root layout. Matching static links stay connected during navigation. Use a unique `data-scroll-key` on a scrolling region such as a sidebar to retain its offset when the destination includes the same region.

```svelte
<nav data-scroll-key="topics"><a href="/guide">Guide</a></nav>
<a href="?status=open" data-preserve-scroll>Open issues</a>
```

By default a new page starts at the top. Add `data-preserve-scroll` to an internal link to keep the current document offset. A fragment target takes precedence, and history traversal restores the saved position.

## URL filters

Use a GET form when a search or filter should survive a reload and appear in a shared link. For example, open `/?q=team&tag=Sales&tag=Productivity` with this page.

```zidren
<form method="get" action="/">
  <input type="search" name="q" value={query.q} aria-label="Search" />
  {#each query_all.tag as tag}
    <input type="hidden" name="tag" value={tag} />
  {/each}
  <button>Search</button>
</form>
<p>Results for {query.q}</p>
```

`query.q` reads the first decoded value or an empty string. `query_all.tag` returns every value in request order or an empty list. A route parameter such as `params.slug` is independent of a query key named `slug`.

Submitting a GET form replaces the query string with the submitted fields. The hidden fields above preserve both tags. By default, same-origin GET forms targeting the current window update the URL and results in place. Add `data-reload` to the form or submit button to force native submission. Server pages and browsers with scripting disabled use native submission.

In a Rust loader or action, `ctx.query.get("q")` returns `Option<&str>` and `ctx.query.all("tag")` returns `&[String]`. See the [Catalog loader](../examples/catalog/app/routes/server.rs) and [checkbox form](../examples/catalog/app/routes/page.zidren) for a complete example.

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

### Route groups

Wrap a directory name in parentheses to organize pages without adding a URL segment. For example, `app/routes/(shop)/items/[id]/page.zidren` serves `/items/42`. The page inherits `(shop)/layout.zidren` and the root layout. Place `server.rs` beside its page. Groups also work for `api.rs`. Conflicting public routes fail validation. Quote paths containing parentheses when using `zidren make page "(shop)/items/[id]"`.

## Component error boundaries

Wrap a component or a group of siblings in a boundary to keep the rest of the page usable when rendering fails.

```html
{#boundary}
  <Recommendations items={data.items} />
{:catch}
  <p>Recommendations are unavailable.</p>
{/boundary}
```

The renderer discards partial output and bindings on failure. A failing catch block propagates to the enclosing boundary. In interactive pages the browser also replaces a failed binding or template event handler with a static snapshot of the catch block. Keep that block simple and independent of the failing data. Its markup is sent to the browser even on success. Reload or navigate to retry. Boundaries do not intercept route loader errors, global effects or arbitrary JavaScript.

## Translated routes

Create `app/locales/en.toml` with `hello = "Hello"` and `app/locales/ro.toml` with `hello = "Salut"`. In `app/routes/[locale]/page.zidren`, write

```html
<h1>{t("hello")}</h1>
<a href="/en">English</a>
<a href="/ro">Română</a>
```

The same page serves `/en` and `/ro`. Use `params.locale` to build links. Once a dictionary exists, `[locale]` only matches an installed filename stem, including regional names such as `pt-BR`. Matching is case-sensitive. Unsupported locales return 404. The document language follows the route on full loads and client navigation.

Pages without a locale parameter use `en` when available, otherwise the first locale in alphabetical order. Components and layouts share the page language. The argument to `t` must be a string literal. Missing translations display the key. Messages are escaped as text. Use flat string dictionaries and quote dotted TOML keys such as `"home.title"`.

## Responsive images

Place a still image named `Cover.jpg` in `app/images` and use it like a component.

```html
<Cover alt="View from the ridge" sizes="(max-width: 700px) 100vw, 50vw" />
```

Use a unique PascalCase name for each PNG, JPEG or WebP source. The compiler applies orientation, preserves aspect ratio and generates AVIF and WebP files with content hashes. Widths include 320, 640, 960, 1280 and 1600 pixels when smaller than the original, plus the original width capped at 1920. The output uses `picture`, `srcset` and intrinsic dimensions. Set `alt=""` for decorative images. The default `sizes` is `100vw`. Use CSS to control the displayed width, for example `picture img { max-width: 100%; height: auto; }`.

Sources are limited to 12 megapixels and 8192 pixels per side. All images in this directory are processed when the project loads. Keep animated images and files that should be served unchanged in `public`.
