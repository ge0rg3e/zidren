//! Adapt the server-rendered documentation for a GitHub Pages project URL.
use crate::markdown::SearchSection;
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::{fs, path::Path, process::Command};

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
            Some("html") if path.ends_with("404.html") => error_page(&read()?, base),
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
