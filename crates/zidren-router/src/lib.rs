use percent_encoding::percent_decode_str;
use std::collections::BTreeMap;

pub type Params = BTreeMap<String, String>;

pub fn decode(path: &str) -> Option<String> {
    let mut segments = Vec::new();
    for piece in path.trim_matches('/').split('/') {
        let s = percent_decode_str(piece).decode_utf8().ok()?;
        if s.contains(['/', '\\', '\0']) || matches!(&*s, "." | "..") {
            return None;
        }
        segments.push(s);
    }
    Some(format!("/{}", segments.join("/")))
}

pub fn resolve<'a>(routes: &'a [String], path: &str) -> Option<(&'a str, Params)> {
    let parts: Vec<_> = path.split('/').collect();
    routes.iter().find_map(|pattern| {
        let mut params = Params::new();
        if pattern.split('/').count() != parts.len() {
            return None;
        }
        for (key, value) in pattern.split('/').zip(&parts) {
            if let Some(name) = key.strip_prefix('[').and_then(|k| k.strip_suffix(']')) {
                if value.is_empty() {
                    return None;
                }
                params.insert(name.into(), value.to_string());
            } else if key != *value {
                return None;
            }
        }
        Some((pattern.as_str(), params))
    })
}

// Sort static segments before parameters, even for nested routes.
pub fn priority(path: &str) -> Vec<(bool, &str)> {
    path.split('/')
        .map(|s| {
            if s.starts_with('[') {
                (true, "")
            } else {
                (false, s)
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches() {
        let mut r = vec!["/posts/[slug]".into(), "/posts/new".into()];
        r.sort_by(|a: &String, b: &String| priority(a).cmp(&priority(b)));
        assert_eq!(resolve(&r, "/posts/new").unwrap().0, "/posts/new");
        assert_eq!(
            resolve(&r, &decode("/posts/one%20two/").unwrap())
                .unwrap()
                .1["slug"],
            "one two"
        );
        assert!(decode("/posts/%2f").is_none());
        assert!(decode("/%2e%2e/file").is_none());
        assert!(resolve(&r, "/posts/").is_none());
    }
}
