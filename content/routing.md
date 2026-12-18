# Routing and layouts

Zidren maps files under `app/routes` to URLs. Put shared navigation in a layout and page content in the matching folder.

## Route files

| File under app/routes | Behavior |
| --- | --- |
| `page.zidren` | Home page |
| `about/page.md` | [Markdown page](/docs/pages.md#markdown-pages) at `/about` |
| `people/loading.zidren` | [Loading state](/docs/navigation.md#loading-states) for client navigation under `/people` |
| `people/404.zidren` | Missing paths under `/people` |
| `people/error.zidren` | Production render failures under `/people` |
| `people/new/page.zidren` | Static path with precedence over a parameter |
| `people/[name]/page.zidren` | Dynamic path with a decoded string in `params.name` |
| `people/[name]/server.rs` | Rust loader and optional form action for the adjacent page |
| `api/people/[id]/api.rs` | Standalone JSON endpoint with a decoded ID |
| `layout.zidren` | Outer layout. Place `<slot />` where child content belongs |
| `people/layout.zidren` | Wraps pages under people inside the outer layout |
| `404.zidren` | Unmatched requests |
| `500.zidren` | Rendering failures in production |

Public files take precedence over dynamic routes. Duplicate patterns and static URL collisions fail compilation. Pages support GET and HEAD. Routes with an action handler also support form POSTs. The root layout also wraps error pages.

Run `zidren check` to validate templates, references and route patterns. Value-dependent failures such as division by zero occur when the route renders. In development the browser shows the diagnostic. In production the error is logged and a generic or custom error page is returned.

See [JSON API routes](/docs/api.md) to serve JSON from a route without a page. An API and a page cannot occupy the same pattern. Use [query parameters](/docs/navigation.md#url-filters) for optional filters.

## Dynamic routes on serverless

For `people/[name]/page.zidren`, the [Vercel Rust adapter](/docs/serverless/vercel.md#dynamic-pages) passes the decoded segment to `params.name`. A new name can be served without a redeploy. A matching static file takes priority in prebuilt output. Static hosting needs concrete page URLs at build time.

The generated serverless adapters accept [Rust JSON endpoints](/docs/serverless.md#rust-api) under `app/routes/api/`. Choose a [native server](/docs/deployment/native.md) for adjacent `server.rs` loaders, middleware or protected pages.

## Route groups

Wrap a directory name in parentheses to share a layout without adding a URL segment. For example, these files put the catalog and checkout inside a shop layout while keeping the help page outside it.

```text
app/routes/layout.zidren
app/routes/(shop)/layout.zidren
app/routes/(shop)/items/[id]/page.zidren
app/routes/(shop)/checkout/page.zidren
app/routes/help/page.zidren
```

A request for `/items/42` renders the root layout, then the shop layout, then the item page with `params.id` set to `"42"`. The checkout URL is `/checkout`. Only the root layout wraps `/help`.

Groups can nest. Keep `server.rs` beside its page. The same URL rules apply to `api.rs`. Two groups that both define `/checkout` cause a route conflict. Quote names containing parentheses in the shell.

```sh
zidren make page "(shop)/items/[id]"
zidren check
```

## Translations and multilingual routes

Use a `[locale]` directory to serve the same page in multiple languages. Create two flat TOML dictionaries with matching keys.

**app/locales/en.toml**

```toml
"shop.title" = "Books"
```

**app/locales/ro.toml**

```toml
"shop.title" = "Cărți"
```

**app/routes/[locale]/books/page.zidren**

```html
<h1>{t("shop.title")}</h1>
<nav>
  <a href="/en/books" lang="en">English</a>
  <a href="/ro/books" lang="ro">Română</a>
</nav>
```

Visit `/en/books` and `/ro/books`. The heading and the document's `lang` attribute follow the selected language, including during [client navigation](/docs/navigation.md). Layouts and components use the same dictionary. Read `params.locale` to get the current route parameter.

Once you add a dictionary, `[locale]` accepts only installed locale names. Matching is case-sensitive, so `pt-BR.toml` matches `pt-BR`. With just the two dictionaries above, `/de/books` returns 404. Routes without a locale parameter use `en` if available, then the alphabetically first locale.

Pass a string literal to `t`. Missing keys display the key itself. Values are escaped as text. Quote dotted keys in TOML to keep the dictionary flat.

## Custom error pages

Create `app/routes/404.zidren` for unknown paths and `app/routes/500.zidren` for production rendering errors. Both use the root layout. Keep these templates independent of route-specific loader fields.

```zidren
<zidren:head title="Page missing" />
<main>
  <h1>Page missing</h1>
  <a href="/">Return home</a>
</main>
```

On the server, `app/routes/docs/404.zidren` handles unknown paths below `/docs`. Use `error.zidren` or `500.zidren` for render failures in production. Keep fallback pages independent of loader data. Development shows diagnostics. A static host uses its own error handling and the root `404.html`.

## Typed routes and link checks

Set `strict_links = true` to check literal root-relative `href` values against routes and assets during project compilation. Runtime expressions still need runtime checks. The language server suggests page paths inside `href` and strategies inside `prefetch`. Rebuild or update the Zidren language server in VS Code to use the new completions.

With strict links enabled the application build also generates Rust helper functions in `crate::urls`. For `app/routes/items/[id]/page.zidren`, call `crate::urls::to_items_by_id("tea pot")` for `Some("/items/tea%20pot")`. Invalid or empty segments return `None`. Each parameter takes one `&str`. The root helper is `to_home()`. Routes that normalize to the same helper name must be renamed.

```rust
let url = crate::urls::to_items_by_id("tea pot");
assert_eq!(url.as_deref(), Some("/items/tea%20pot"));
```

Run `zidren check` after moving a route to find broken literal links.

## Shared layout

Create `app/routes/people/layout.zidren`. Both static and dynamic people pages will render inside this layout.

```zidren
<nav><a href="/">Home</a></nav>
<main><slot /></main>
```

## External layout scripts

Place trusted JavaScript in `public/site.js` and reference it at the top level of `layout.zidren`.

```zidren
<slot />
<script src="/site.js" type="module" defer></script>
```

Use a static root-relative `src`, optional `type` and optional boolean `defer`. Keep the closing tag and leave the body empty. The compiler recognizes external script tags and attributes regardless of ASCII case. A leading plain `<script>` remains the Zidren language block.

Zidren collects scripts at the end of the document. The innermost layout takes precedence for duplicate URLs. Client-rendered pages load scripts after mounting. A client navigation loads any newly required URL once and keeps existing scripts active across visits. Use delegated event listeners on `document` for elements that may be replaced. For setup that needs the new DOM, call your initializer once when the script loads and register it with `document.addEventListener("zidren:navigate", init)`. Zidren fires this event after each successful in-place page change, including Back and Forward. Reload the document after editing a script.
