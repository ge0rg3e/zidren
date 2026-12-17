# Navigation

Client navigation is enabled by default on hybrid and client pages. Use regular links in a component. Add `data-reload` when a link should load a new document.

```zidren
<a href="/projects/42">Open project</a>
<a href="/projects/42" data-reload>Open with a full page load</a>
```

## Page transitions

A direct visit uses the selected rendering mode. With JavaScript enabled, ordinary same-origin clicks request the next route from the server. It runs the loader with the current session and returns markup or a compiled view, metadata, bindings and the stylesheet reference. The frontend waits for new styles, replaces the body and starts the new route with fresh state. This also resets layout state and unsaved form fields. Keep persistent data on the server.

The browser restores scroll positions on Back and Forward. History visits request fresh content. Only the latest navigation can update the page, and pending form actions finish before the next loader runs. The document root has `aria-busy="true"` while waiting. The runtime moves focus to the fragment target or main content.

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

For these development features, use the [CLI from a source checkout](/docs/installation.md#development-build). Add this table to `zidren.toml`.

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

Prefetch defaults to `none`. Hover also responds to keyboard focus. Viewport uses IntersectionObserver. The helper skips cross-origin links, downloads and browsers reporting Data Saver. It bounds pending hints and reuses a public navigation response for up to ten seconds. History visits still load fresh data. Submissions and completed navigations clear the cache. Static exports and native navigation use browser document hints. Backend projects skip speculative requests. Enabling prefetch adds a small script even to server-rendered pages.

## View transitions

Set `navigation_options.transition_ms = 0` to disable the default transition. For finer control define `@view-transition` in your CSS and style the view-transition pseudo-elements. Respect reduced motion in custom animations.

## Loading states

Place static markup in `app/routes/loading.zidren` or a nested file such as `app/routes/docs/loading.zidren`. Client navigation shows the closest matching status panel after 150 ms. Style `[data-zidren-loading]` in `app/global.css`. For a minimal panel, save the following markup in the loading file.

```zidren
<p>Loading the next page...</p>
```

Full document loads use the browser's own loading behavior.

## Native links

Links with `data-reload`, `download`, `rel="external"`, a different target, or a filename extension use native navigation. Same-page anchors, modified clicks and external links retain normal browser behavior. If the server cannot supply a navigation response, the browser opens the URL normally. To use native navigation throughout the project, add this line to `zidren.toml` and rebuild for deployment.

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

Submitting a GET form replaces the query string with the submitted fields. The hidden fields above preserve both tags. By default, same-origin GET forms targeting the current window update the URL and results in place. Add `data-reload` to the form or submit button to force native submission. Server pages and browsers with scripting disabled use native submission.

In a Rust loader or action, `ctx.query.get("q")` returns `Option<&str>` and `ctx.query.all("tag")` returns `&[String]`.
