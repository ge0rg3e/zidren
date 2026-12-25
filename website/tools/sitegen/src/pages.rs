//! Adapt the server-rendered documentation for a GitHub Pages project URL.
use crate::markdown::SearchSection;
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::{fs, path::Path, process::Command};

const ANALYTICS: &str = r#"<script defer data-website-id="f481f656-8db7-4ddd-b864-636e859bb5d4" data-domain="zidren.org" src="https://cloud.openwebtrack.one/script.js"></script>"#;

// Keep directory indexes on disk. A direct visit to an old bookmark should
// also show the directory URL before analytics reads the location.
const CLEAN_INDEX: &str = r#"<script>if(location.protocol!=="file:"&&location.pathname.endsWith("/index.html")){const u=new URL(location.href);u.pathname=u.pathname.slice(0,-10);history.replaceState(history.state,"",u.href)}</script>"#;

// Restore the sidebar before first paint without intercepting link navigation.
fn add_sidebar_state(html: &mut String) {
    const SCRIPT: &str = include_str!("sidebar.js");
    if html.contains(r#"id="docs-links""#) {
        if let Some(end) = html.rfind("</body>") {
            html.insert_str(end, &format!("<script>{SCRIPT}</script>"));
        }
    }
}

fn directory_links(html: &mut String) {
    // Zidren's relative export uses ./ or ../ for every local page.
    let mut removals = Vec::new();
    for (start, _) in html.match_indices(" href=\"") {
        let start = start + " href=\"".len();
        let Some((href, _)) = html[start..].split_once('"') else {
            continue;
        };
        let path = href.split(['?', '#']).next().unwrap();
        if (path.starts_with("./") || path.starts_with("../")) && path.ends_with("/index.html") {
            let end = start + path.len();
            removals.push(end - "index.html".len()..end);
        }
    }
    for range in removals.into_iter().rev() {
        html.replace_range(range, "");
    }
}

fn add_analytics(html: &mut String) -> Result<(), &'static str> {
    let end = html.find("</head>").ok_or("Missing closing head tag")?;
    if !html[..end].contains(ANALYTICS) {
        html.insert_str(end, ANALYTICS);
    }
    Ok(())
}

fn local(url: &str) -> bool {
    url.starts_with('/') && !url.starts_with("//")
}

// A Pages 404 is served at the requested URL, at an unknown directory depth.
fn error_page(input: &str, base: &str) -> String {
    input.replacen("<head>", &format!(r#"<head><base href="{base}/">"#), 1)
}

fn markdown(input: &str, base: &str) -> String {
    let mut positions = Vec::new();
    for (event, span) in Parser::new_ext(input, Options::all()).into_offset_iter() {
        if let Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) = event {
            if local(&dest_url) {
                if let Some(at) = input[span.clone()].rfind("](/") {
                    positions.push(span.start + at + 2);
                }
            }
        }
    }
    positions.sort_unstable();
    let mut output = input.to_owned();
    for at in positions.into_iter().rev() {
        output.insert_str(at, base);
    }
    output
}

fn rewrite(dir: &Path, base: &str) -> Result<(), Box<dyn std::error::Error>> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            rewrite(&path, base)?;
            continue;
        }
        let read = || fs::read_to_string(&path);
        let output = match path.extension().and_then(|s| s.to_str()) {
            Some("html") => {
                let mut html = read()?;
                if path.ends_with("404.html") {
                    html = error_page(&html, base);
                }
                directory_links(&mut html);
                add_sidebar_state(&mut html);
                if path.ends_with("index.html") {
                    let end = html.find("</head>").ok_or("Missing closing head tag")?;
                    html.insert_str(end, concat!(
                        r#"<meta property="og:site_name" content="Zidren">"#,
                        r#"<meta property="og:image:type" content="image/png">"#,
                        r#"<meta property="og:image:width" content="755">"#,
                        r#"<meta property="og:image:height" content="585">"#,
                        r#"<meta property="og:image:alt" content="Zidren logo over stacked layers with the Rust crab">"#,
                        r#"<meta name="twitter:image:alt" content="Zidren logo over stacked layers with the Rust crab">"#,
                    ));
                    html.insert_str(end, CLEAN_INDEX);
                }
                add_analytics(&mut html).map_err(|e| format!("{}: {e}", path.display()))?;
                html
            }
            Some("md") => markdown(&read()?, base),
            Some("txt") if path.ends_with("llms.txt") || path.ends_with("llms-full.txt") => {
                markdown(&read()?, base)
            }
            Some("json") if path.ends_with("search.json") => {
                let mut sections: Vec<SearchSection> = serde_json::from_str(&read()?)?;
                for section in &mut sections {
                    if local(&section.url) {
                        section.url.insert_str(0, base);
                    }
                }
                serde_json::to_string(&sections)?
            }
            _ => continue,
        };
        fs::write(path, output)?;
    }
    Ok(())
}

pub fn build(root: &Path, base: &str) -> Result<(), String> {
    let base = base.trim_end_matches('/');
    if !base.is_empty()
        && (!base.starts_with('/')
            || base[1..].split('/').any(|s| {
                s.is_empty()
                    || matches!(s, "." | "..")
                    || !s
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
            }))
    {
        return Err("Expected a Pages path such as /website or /".into());
    }
    crate::generate::generate(root)?;
    let status = Command::new("zidren")
        .args(["build", "--static"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("Cannot start zidren: {e}"))?;
    if !status.success() {
        return Err("Static build failed".into());
    }
    let dir = root.join("dist/static");
    rewrite(&dir, base).map_err(|e| e.to_string())?;
    fs::write(dir.join(".nojekyll"), "").map_err(|e| e.to_string())?;
    println!("GitHub Pages artifact: dist/static at {base}/");
    Ok(())
}

#[test]
fn prefix_only_local_links() {
    assert_eq!(
        error_page("<head></head>", "/website"),
        r#"<head><base href="/website/"></head>"#
    );
    let input = "[Guide](/docs.md#top)\n\n    [Example](/docs.md)\n";
    assert_eq!(
        markdown(input, "/website"),
        input.replacen("/docs.md", "/website/docs.md", 1)
    );
}

#[test]
fn analytics_appears_once_inside_the_head() {
    let mut html = String::from("<head><title>Zidren</title></head><body></body>");
    add_analytics(&mut html).unwrap();
    add_analytics(&mut html).unwrap();
    assert_eq!(
        html,
        format!("<head><title>Zidren</title>{ANALYTICS}</head><body></body>")
    );
    assert!(add_analytics(&mut String::from("<body></body>")).is_err());
}

#[test]
fn clean_only_generated_page_links() {
    let mut html = String::from(
        r#"<a href="./index.html">index.html</a><a href="../../docs/index.html?q=index.html#top">Docs</a>"#,
    );
    directory_links(&mut html);
    assert_eq!(
        html,
        r#"<a href="./">index.html</a><a href="../../docs/?q=index.html#top">Docs</a>"#
    );
    for url in [
        "https://example.com/index.html",
        "//example.com/index.html",
        "./docs.md",
        "./image.svg",
        "#index.html",
        "./?next=/index.html",
    ] {
        let link = format!(r#"<a href="{url}">Link</a>"#);
        let mut html = link.clone();
        directory_links(&mut html);
        assert_eq!(html, link);
    }
}

#[test]
fn sidebar_state_only_on_documentation_pages() {
    let mut home = String::from("<body><nav></nav></body>");
    add_sidebar_state(&mut home);
    assert!(!home.contains("<script>"));
    let mut docs = String::from(r#"<body><nav id="docs-links"></nav></body>"#);
    add_sidebar_state(&mut docs);
    assert!(docs.contains("</nav><script>"));
    assert!(docs.ends_with("</script></body>"));
}
