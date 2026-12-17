use crate::{Fragment, local_path};
use std::collections::BTreeMap;
use url::Url;

#[derive(Default)]
pub struct Seo {
    pub site_url: String,
    pub image: String,
    pub twitter_card: String,
}

pub fn seo_url(value: &str) -> bool {
    if value.contains(['\\', '#']) || value.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return false;
    }
    if local_path(value) {
        return !value.split('?').next().unwrap().split('/').any(|s| {
            matches!(
                s.to_ascii_lowercase().replace("%2e", ".").as_str(),
                "." | ".."
            )
        });
    }
    let lower = value.to_ascii_lowercase();
    (lower.starts_with("https://") || lower.starts_with("http://"))
        && Url::parse(value).is_ok_and(|url| {
            url.has_host() && url.username().is_empty() && url.password().is_none()
        })
}

impl Seo {
    // Use decoded route segments, never the incoming Host, query or fragment.
    pub fn route_url(&self, route: &str, params: &BTreeMap<String, String>) -> Option<String> {
        let mut url = Url::parse(&self.site_url).ok()?;
        {
            let mut path = url.path_segments_mut().ok()?;
            path.pop_if_empty();
            for part in route.split('/').filter(|s| !s.is_empty()) {
                let segment = match part.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                    Some(key) => params.get(key)?.as_str(),
                    None => part,
                };
                path.push(segment);
            }
            path.push("");
        }
        Some(url.into())
    }

    fn absolute(&self, value: &str) -> String {
        if local_path(value) && !self.site_url.is_empty() {
            format!("{}{}", self.site_url.trim_end_matches('/'), value)
        } else {
            value.to_owned()
        }
    }

    pub fn apply(
        &self,
        page: &mut Fragment,
        title: &str,
        route: &str,
        params: &BTreeMap<String, String>,
    ) {
        if !route.starts_with('/')
            || (self.site_url.is_empty()
                && page.canonical.is_none()
                && page.image.is_none()
                && page.og_type.is_none())
        {
            return;
        }
        page.canonical = page
            .canonical
            .as_deref()
            .map(|s| self.absolute(s))
            .or_else(|| self.route_url(route, params));
        let tags = &mut page.social;
        let image = page.image.as_deref().unwrap_or(&self.image);
        let card = if self.twitter_card.is_empty() {
            if image.is_empty() {
                "summary"
            } else {
                "summary_large_image"
            }
        } else {
            &self.twitter_card
        };
        tags.insert("twitter:card".into(), card.into());
        tags.insert(
            "og:type".into(),
            page.og_type.as_deref().unwrap_or("website").into(),
        );
        if let Some(url) = &page.canonical {
            tags.insert("og:url".into(), url.clone());
        }
        for prefix in ["og", "twitter"] {
            tags.insert(
                format!("{prefix}:title"),
                page.title.as_deref().unwrap_or(title).into(),
            );
            if let Some(description) = &page.description {
                tags.insert(format!("{prefix}:description"), description.clone());
            }
            if !image.is_empty() {
                tags.insert(format!("{prefix}:image"), self.absolute(image));
            }
        }
    }
}
