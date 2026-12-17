use std::collections::BTreeSet;

fn local(url: &str) -> bool {
    url.starts_with('/') && !url.starts_with("//")
}

fn decoded(value: &str) -> Option<String> {
    let url = value.replace("&#39;", "'").replace("&amp;", "&");
    zidren_router::decode(url.split(['?', '#']).next().unwrap())
}

// Zidren renders attributes with double quotes and escapes text and quotes.
// Read only anchor tags from the rendered fragment, never scripts or examples.
pub(super) fn destinations(mut html: &str) -> BTreeSet<String> {
    let mut paths = BTreeSet::new();
    while let Some((_, rest)) = html.split_once('<') {
        let Some((tag, tail)) = rest.split_once('>') else {
            break;
        };
        html = tail;
        let name = tag.split_ascii_whitespace().next().unwrap_or("");
        if matches!(name, "script" | "style") {
            html = tail
                .split_once(&format!("</{name}>"))
                .map_or("", |(_, after)| after);
            continue;
        }
        if !name.eq_ignore_ascii_case("a") {
            continue;
        }
        let mut parts = tag.split('"');
        while let (Some(attrs), Some(value)) = (parts.next(), parts.next()) {
            if !attrs
                .split_ascii_whitespace()
                .next_back()
                .is_some_and(|a| a.eq_ignore_ascii_case("href="))
                || !local(value)
            {
                continue;
            }
            if let Some(path) = decoded(value) {
                paths.insert(path);
            }
        }
    }
    paths
}

fn relative_url(url: &str, prefix: &str, pages: &BTreeSet<String>) -> String {
    if !local(url) {
        return url.to_owned();
    }
    let end = url.find(['?', '#']).unwrap_or(url.len());
    let (path, suffix) = url.split_at(end);
    let path = path
        .strip_suffix('/')
        .filter(|p| !p.is_empty())
        .unwrap_or(path);
    let mut result = format!("{prefix}{}", &path[1..]);
    if decoded(path).is_some_and(|decoded| pages.contains(&decoded)) {
        if path != "/" {
            result.push('/');
        }
        result.push_str("index.html");
    } else if url[..end].ends_with('/') && path != "/" {
        result.push('/');
    }
    result.push_str(suffix);
    result
}

fn relative_css(css: &str, prefix: &str) -> String {
    let mut parts = css.split("url(");
    let mut out = parts.next().unwrap().to_owned();
    for part in parts {
        out.push_str("url(");
        let url = part.trim_start_matches([' ', '\'', '"']);
        out.push_str(&part[..part.len() - url.len()]);
        if local(url) {
            out.push_str(prefix);
            out.push_str(&url[1..]);
        } else {
            out.push_str(url);
        }
    }
    out
}

// Zidren emits quoted attributes with escaped values. Only transform URL
// attributes in rendered tags, never text, code examples or script contents.
pub(super) fn relative_html(input: &str, output: &str, pages: &BTreeSet<String>) -> String {
    let depth = output[1..].matches('/').count();
    let prefix = if depth == 0 {
        "./".to_owned()
    } else {
        "../".repeat(depth)
    };
    let mut result = String::with_capacity(input.len());
    let mut rest = input;
    while let Some((text, tag)) = rest.split_once('<') {
        result.push_str(text);
        result.push('<');
        let Some((tag, tail)) = tag.split_once('>') else {
            result.push_str(tag);
            return result;
        };
        let mut parts = tag.split('"');
        let mut attrs = parts.next().unwrap();
        result.push_str(attrs);
        while let Some(value) = parts.next() {
            result.push('"');
            let key = attrs.split_ascii_whitespace().next_back().unwrap_or("");
            match key.to_ascii_lowercase().as_str() {
                "href=" | "src=" | "poster=" | "action=" | "formaction=" => {
                    result.push_str(&relative_url(value, &prefix, pages));
                }
                "srcset=" if !value.contains("data:") => {
                    for (i, candidate) in value.split(',').enumerate() {
                        if i > 0 {
                            result.push_str(", ");
                        }
                        result.push_str(&relative_url(candidate.trim(), &prefix, pages));
                    }
                }
                "style=" => result.push_str(&relative_css(value, &prefix)),
                _ => result.push_str(value),
            }
            let Some(next) = parts.next() else { break };
            result.push('"');
            result.push_str(next);
            attrs = next;
        }
        result.push('>');
        rest = tail;
        if tag == "style"
            && let Some((css, after)) = tail.split_once("</style>")
        {
            result.push_str(&relative_css(css, &prefix));
            result.push_str("</style>");
            rest = after;
        } else if tag.split_ascii_whitespace().next() == Some("script")
            && let Some((js, after)) = tail.split_once("</script>")
        {
            result.push_str(js);
            result.push_str("</script>");
            rest = after;
        }
    }
    result.push_str(rest);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portable_links_distinguish_pages_from_assets_and_examples() {
        let pages = BTreeSet::from(["/".into(), "/docs".into()]);
        let html = r##"<style>body{background:url(/image.png)}</style><a href="/docs?q=1#title">href="/"</a><img src="/mark.svg"><a href="//example.org"><a href="#section"><a href="/"><script>const text = '<a href="/docs">'</script>"##;
        let result = relative_html(html, "/docs/start/index.html", &pages);
        assert!(result.contains("url(../../image.png)"));
        assert!(result.contains(r#"href="../../docs/index.html?q=1#title">href="/""#));
        assert!(result.contains(r#"src="../../mark.svg""#));
        assert!(
            result.contains(
                r##"href="//example.org"><a href="#section"><a href="../../index.html""##
            )
        );
        assert!(result.contains(r#"const text = '<a href="/docs">'"#));
        assert_eq!(relative_url("/docs/", "./", &pages), "./docs/index.html");
        assert_eq!(relative_url("/docs.md", "./", &pages), "./docs.md");
    }
}
