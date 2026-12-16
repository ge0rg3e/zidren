use anyhow::{Result, ensure};
use std::{fs, path::Path};

pub fn width(root: &Path) -> Result<usize> {
    let file = root.join("zidren.toml");
    if !file.exists() {
        return Ok(2);
    }
    let config = fs::read_to_string(file)?.parse::<toml::Value>()?;
    let Some(value) = config.get("format").and_then(|v| v.get("indent")) else {
        return Ok(2);
    };
    let width = value.as_integer().unwrap_or_default();
    ensure!(
        (1..=8).contains(&width),
        "format.indent must be 1 through 8"
    );
    Ok(width as usize)
}

// Keep inline whitespace, literal text and attribute values intact.
pub fn document(text: &str, width: usize) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut output = String::new();
    let mut stack: Vec<String> = vec![];
    let mut raw = None;
    let mut comment = false;
    for line in text.lines() {
        let s = line.trim();
        if let Some(end) = raw {
            output.push_str(line);
            output.push_str(newline);
            if line.contains(end) {
                raw = None
            }
            continue;
        }
        let mut depth = stack.len();
        let code = stack.iter().any(|tag| tag == "script" || tag == "style");
        if s.starts_with("<!--") && !s.contains("-->") {
            raw = Some("-->")
        }
        if let Some(tag) = ["pre", "textarea", "code", "svg"]
            .into_iter()
            .find(|t| s.starts_with(&format!("<{t}>")) || s.starts_with(&format!("<{t} ")))
        {
            let end = match tag {
                "pre" => "</pre>",
                "textarea" => "</textarea>",
                "code" => "</code>",
                _ => "</svg>",
            };
            if !s.contains(end) {
                raw = Some(end)
            }
        } else if s.starts_with("</") && s.ends_with('>') {
            if stack.last().is_some_and(|tag| tag == &s[2..s.len() - 1]) {
                stack.pop();
                depth = stack.len();
            }
        } else if code {
            if comment {
                comment = !s.contains("*/");
            } else if s.starts_with("/*") {
                comment = !s.contains("*/");
            } else if !s.starts_with("//") {
                if s.starts_with('}') && stack.last().is_some_and(|t| t == "{") {
                    stack.pop();
                    depth = stack.len();
                }
                if s.ends_with('{') {
                    stack.push("{".into())
                }
            }
        } else if s.starts_with("{:") {
            depth = depth.saturating_sub(1);
        } else if s.starts_with("{/")
            && s.ends_with('}')
            && stack.last().is_some_and(|t| t == &s[2..s.len() - 1])
        {
            stack.pop();
            depth = stack.len();
        } else if let Some(op) = s.strip_prefix("{#") {
            let name = op.split([' ', '}']).next().unwrap();
            if !s.contains(&format!("{{/{name}}}")) {
                stack.push(name.to_owned())
            }
        } else if let Some(op) = s.strip_prefix('<') {
            let name = op.split([' ', '>', '/']).next().unwrap();
            if name.starts_with(char::is_alphabetic)
                && s.ends_with('>')
                && !s.ends_with("/>")
                && !s.contains(&format!("</{name}>"))
                && !matches!(
                    name,
                    "area"
                        | "base"
                        | "br"
                        | "col"
                        | "embed"
                        | "hr"
                        | "img"
                        | "input"
                        | "link"
                        | "meta"
                        | "param"
                        | "source"
                        | "track"
                        | "wbr"
                )
            {
                stack.push(name.to_owned())
            }
        }
        if !s.is_empty() {
            if code || s.starts_with(['<', '{']) {
                output.push_str(&" ".repeat(depth * width));
                if code
                    && let Some((lhs, rhs)) = s.split_once('=')
                    && lhs.starts_with("let ")
                    && !rhs.starts_with('=')
                {
                    output.push_str(lhs.trim_end());
                    output.push_str(" = ");
                    output.push_str(rhs.trim_start());
                } else {
                    output.push_str(s)
                }
            } else {
                output.push_str(line)
            }
        }
        output.push_str(newline);
    }
    output
}

#[test]
fn formats_blocks_without_rewriting_literals() {
    let input = "<script>\nlet mut x=1\n</script>\n<main>\n{#if x}\n<pre>\n test  \n</pre>\n{:else}\n<br>\n{/if}\n</main>";
    let formatted = document(input, 2);
    assert_eq!(
        formatted,
        "<script>\n  let mut x = 1\n</script>\n<main>\n  {#if x}\n    <pre>\n test  \n</pre>\n  {:else}\n    <br>\n  {/if}\n</main>\n"
    );
    assert_eq!(document(&formatted, 2), formatted);
}
