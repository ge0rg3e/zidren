# Navigation

Client navigation is enabled by default on hybrid and client pages. Use regular links in a component. Add `data-reload` when a link should load a new document.

```zidren
<a href="/projects/42">Open project</a>
<a href="/projects/42" data-reload>Open with a full page load</a>
```

## Page transitions

Same-origin clicks run the next loader with the current session. Once styles load, Zidren replaces the body and resets local state, including layout state and unsaved fields. Persist important data on the server.

Back and Forward restore scroll and fetch fresh content. Pending actions finish before loading. Only the latest navigation updates the page. While waiting, the root has `aria-busy="true"`. Focus moves to the fragment or main content.

## Scroll position

New pages open at the top. A URL fragment scrolls to the matching ID. Give independent scroll containers such as a sidebar a unique, stable `data-scroll-key` across routes. Use `data-preserve-scroll` on a link to keep the document position while changing a filter.

```zidren
<nav data-scroll-key="guides">
  <a href="/docs/pages">Pages</a>
  <a href="/docs/state">State</a>
</nav>
<a href="?status=active" data-preserve-scroll>Active</a>
```

Keep shared stylesheets as matching top-level links in a common layout. Zidren leaves them attached while swapping page content.

## Link prefetching

Add this table to `zidren.toml`.

```toml
[navigation_options]
prefetch = "hover"
transition_ms = 140
```

```zidren
<a href="/docs" prefetch="viewport">Read the guide</a>
<a href="/news" prefetch="hover">News</a>
<a href="/settings" prefetch="none">Settings</a>
```

Prefetch defaults to `none`. Hover includes focus. Viewport uses `IntersectionObserver`. External links, downloads and Data Saver are skipped.

Public responses last up to ten seconds. History visits fetch fresh data. Submissions and navigations clear the cache. Static and native navigation use document hints. Backend projects skip speculative requests. Enabling prefetch adds JavaScript.

## View transitions

Set `navigation_options.transition_ms = 0` to disable the default transition. For finer control define `@view-transition` in your CSS and style the view-transition pseudo-elements. Respect reduced motion in custom animations.

## Loading states

Place static markup in `app/routes/loading.zidren` or a nested file such as `app/routes/docs/loading.zidren`. Client navigation shows the closest matching status panel after 150 ms. Style `[data-zidren-loading]` in `app/global.css`. For a minimal panel, save the following markup in the loading file.

```zidren
<p>Loading the next page...</p>
```

Full document loads use the browser's own loading behavior.

## Native links

External links, downloads, anchors, modified clicks, file extensions, other targets, `rel="external"` and `data-reload` use native navigation. To make it the default, rebuild with this setting in `zidren.toml`.

```toml
navigation = false
```

This leaves reactive bindings and enhanced POST actions enabled. Remove the setting to restore client navigation.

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

GET replaces the query. Preserve values with hidden inputs. Same-window, same-origin forms update in place. Server pages, disabled JavaScript or `data-reload` on the form or button use native submission.

In a Rust loader or action, `ctx.query.get("q")` returns `Option<&str>` and `ctx.query.all("tag")` returns `&[String]`.
