# Pages and syntax

## A dynamic page

Create `app/routes/people/[name]/page.zidren` and visit `/people/Ada`.

```zidren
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

## Markdown pages

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build).

Write `app/routes/about/page.md` in place of `page.zidren`. Parent layouts, components, static exports and live reload work with Markdown routes. Use trusted project sources because raw HTML and component tags enter the template compiler.

```md
# About this project

Read the **guide** or inspect the example.

<Card title="Getting started" />

[Back home](/)
```

Fenced code, inline code, tables and strikethrough are supported. Keep component tags on separate lines with blank lines around them.

## Rendering modes

Set `render = "hybrid"` in `zidren.toml` to choose the project default. Override it for a route with one top-level tag in `page.zidren`. Put it after the optional leading script block.

```zidren
<zidren:options render="client" />
```

| Mode | Initial document | Browser behavior |
| --- | --- | --- |
| `hybrid` (default) | Full HTML from Rust | Zidren attaches bindings and handlers to the existing DOM. Static production pages with native navigation need no runtime. |
| `client` | Metadata, styles and a compiled view | The browser evaluates interpolations, builds the page and activates bindings. The body requires JavaScript. |
| `server` | Full HTML from Rust | Native links and forms. Local interactivity requires [opt-in islands](/docs/components.md#islands-and-deferred-javascript). |

The choice covers the page and its layouts. Explicit external scripts still run on server pages. Rendering and navigation are separate settings. Client navigation between hybrid and client pages preserves the document. Entering a server page loads a new document.

In all modes Rust handles route matching, loaders, access checks, initial data and template structure such as loops. Client rendering still needs the Zidren server. Only use public values in browser expressions.

To embed selected public pages in a standalone server, see [Prerendering and regeneration](/docs/deployment.md#prerendering-and-regeneration).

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

See [native SEO](/docs/seo.md) to set `image`, `type` and `canonical` on the same tag and generate social previews.

## Expressions and bindings

| Syntax | Use |
| --- | --- |
| `let count = 3` | Immutable local binding |
| `let mut count = 3` | State that a browser event can update |
| `let total = derived(count * 8)` | Recompute when a dependency changes |
| `prop title` | Required input to a component |
| `params.slug` | Decoded route segment |
| `query.q` and `query_all.tag` | First value or all values of a query key |
| `data.tasks` | Field returned by a Rust loader |
| `form.error` and `form.success` | Feedback from a page action |
| `actions.save` | Name submitted by an action form |

Use `+`, `-`, `*`, `/` and `%` for integer arithmetic. Compare values with `==`, `!=`, `<`, `>`, `<=` and `>=`. Use `!`, `&&` and `||` for boolean logic. Call server functions in Rust handlers. See [client state](/docs/state.md) for named events and [keyed lists](/docs/state.md#keyed-lists).

## Template rules

- An optional leading `<script>` accepts one `let name = expression` or `prop name` per line. A trailing semicolon is optional. Line comments start with `//`.
- Expressions support double-quoted strings, signed integers, booleans, arrays, local names, `params.name`, parentheses, arithmetic, comparisons, boolean operators and string concatenation. A condition requires a boolean. Iterate arrays with `{#each items as item}`.
- Interpolation escapes text and attributes. Use `href="/people/{name}"` for interpolation and `hidden={false}` for boolean attributes. Encode URL components separately when composing links. Use trusted templates and styles.
- Close tags explicitly except HTML void elements. Use `&lt;` to show a literal opening angle bracket in text.
- An optional trailing `<style>` scopes ordinary selectors to the component. Use `:global(body)` for a global selector. Simple selector lists, media queries and supports rules are supported. Complex selector arguments, nested CSS, keyframes and preprocessors are outside this first subset.
- The server evaluates the initial state. By default, only templates with interactive state, handlers or action forms need generated browser code.
