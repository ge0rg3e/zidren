use anyhow::{Result, bail, ensure};

// Target the last compound selector so descendants owned by a child
// component never inherit the parent's local selectors.
fn selector(s: &str, scope: &str) -> Result<String> {
    let s = s.trim();
    ensure!(!s.is_empty(), "Expected a CSS selector");
    if let Some(global) = s.strip_prefix(":global(").and_then(|s| s.strip_suffix(')')) {
        return Ok(global.to_owned());
    }
    let i = s.rfind([' ', '>', '+', '~']).map_or(0, |i| i + 1);
    let at = s[i..].find(':').map_or(s.len(), |j| i + j);
    Ok(format!("{}[{scope}]{}", &s[..at], &s[at..]))
}

pub fn scoped(mut css: &str, scope: &str) -> Result<String> {
    let mut out = String::new();
    while !css.trim().is_empty() {
        css = css.trim_start();
        if let Some(comment) = css.strip_prefix("/*") {
            css = comment
                .split_once("*/")
                .ok_or_else(|| anyhow::anyhow!("Unclosed CSS comment"))?
                .1;
            continue;
        }
        let Some((head, body)) = css.split_once('{') else {
            bail!("Expected CSS rule")
        };
        let mut depth = 1;
        let mut end = None;
        let mut quote = None;
        let mut escaped = false;
        for (i, c) in body.char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            if c == '\\' {
                escaped = true;
                continue;
            }
            if let Some(q) = quote {
                if c == q {
                    quote = None
                }
                continue;
            }
            match c {
                '"' | '\'' => quote = Some(c),
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        end = Some(i);
                        break;
                    }
                }
                _ => (),
            }
        }
        let Some(end) = end else {
            bail!("Unclosed CSS rule")
        };
        let rule = &body[..end];
        css = &body[end + 1..];
        if head.starts_with("@media ") || head.starts_with("@supports ") {
            out.push_str(&format!("{head}{{{}}}", scoped(rule, scope)?));
        } else {
            ensure!(
                !head.starts_with('@') && !head.contains('}'),
                "Unsupported CSS rule: {head}"
            );
            let selectors = head
                .split(',')
                .map(|s| selector(s, scope))
                .collect::<Result<Vec<_>>>()?;
            out.push_str(&format!("{}{{{rule}}}\n", selectors.join(",")));
        }
    }
    Ok(out)
}
