# Native SEO

Canonical links, Open Graph tags and Twitter Cards appear in initial HTML for all rendering modes and [static exports](/docs/deployment.md#static-site-generation).

## Set the public URL

Add this section to the end of `zidren.toml`. Use the public address where readers will find the site, including the project path if you deploy under a subdirectory.

```toml
[seo]
site_url = "https://example.org/blog"
image = "/share.png"
sitemap = true
robots = true
```

Only `site_url` is required in this section. Use an absolute HTTP or HTTPS URL without a query string or fragment. Put the default preview image in `public/share.png`, or omit `image` if you have no default.

For a custom domain such as `https://zidren.org/`, set `site_url = "https://zidren.org/"`. A local image path such as `/share.png` then resolves to `https://zidren.org/share.png`.

## Customize a page

Create `app/routes/guides/static/page.zidren` and place its preview image in `public/static-guide.png`. If the page already has a [metadata block](/docs/pages.md#page-metadata), add the fields to that block.

```zidren
<zidren:head
  title="Building a static site"
  description="Publish a Rust site with Zidren."
  image="/static-guide.png"
  type="article"
/>

<main><h1>Building a static site</h1></main>
```

With the example configuration, a visit to `/guides/static?ref=newsletter` produces these values in the document head.

| HTML field | Value |
| --- | --- |
| Canonical link and `og:url` | `https://example.org/blog/guides/static/` |
| `og:title` and `twitter:title` | Building a static site |
| `og:description` and `twitter:description` | Publish a Rust site with Zidren. |
| `og:image` and `twitter:image` | `https://example.org/blog/static-guide.png` |
| `og:type` | `article` |
| `twitter:card` | `summary_large_image` |

The default Open Graph type is `website`. Zidren chooses `summary_large_image` when an image is available and `summary` otherwise. Set `twitter_card` in `[seo]` to either value to override this choice across the site.

## Canonical URLs

Automatic canonical URLs use the concrete route parameters, omit the query string and end with a slash. If two routes show the same article, set the preferred URL on the alias page.

```zidren
<zidren:head title="Building a static site" canonical="/guides/static/" />
```

Both `canonical` and `image` accept a path starting with one slash or an absolute HTTP or HTTPS URL. Use an absolute URL when the original article or image lives on another domain.

## Sitemap and robots.txt

Both switches default to `false`. Sitemaps include pages, locales and [explicit paths](/docs/deployment.md#dynamic-paths). Static builds add discovered links. [Dynamic requests](/docs/serverless/vercel.md#dynamic-pages) leave the sitemap unchanged.

```toml
static.paths = ["/posts/hello", "/posts/second"]

[seo]
site_url = "https://example.org/blog"
sitemap = true
robots = true
exclude = ["/account", "/old-guide", "/drafts/[slug]"]
```

Keep `static.paths` above the first TOML section. Use `exclude` to omit exact paths or route templates from the sitemap. Add aliases explicitly. Exclusion alone leaves pages accessible.

Generated `robots.txt` permits crawling and links to any sitemap. Files in `public/` override each generated file independently. Serve crawler rules at the domain root.

## Verify the output

Run `zidren dev` and inspect the page source for `rel="canonical"`, `og:image` and `twitter:card`. Open `/sitemap.xml` and `/robots.txt` on the development server. The URLs inside should use your configured public address.

For a static build, run `zidren build --static` and inspect `dist/static/guides/static/index.html`, `dist/static/sitemap.xml` and `dist/static/robots.txt`. Check that each preview image exists at the URL shown in the HTML.
