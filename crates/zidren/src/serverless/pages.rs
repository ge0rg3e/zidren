use crate::{Site, optimize};
use anyhow::{Result, ensure};
use serde_json::json;
use std::{fs, path::Path};

#[path = "page_data.rs"]
#[allow(dead_code)]
mod page_data;

/// Freeze the same template instructions used by the native server. The
/// function never needs the compiler, the project tree or a writable disk.
pub(super) fn generate(site: &Site, dir: &Path, public: &Path, src: &mut String) -> Result<()> {
    let patterns: Vec<_> = site.routes.iter().filter(|r| r.contains('[')).collect();
    fs::write(
        dir.join("zidren-pages.json"),
        serde_json::to_vec(&patterns)?,
    )?;
    let (url, js) = optimize::dynamic_runtime(site)?;
    let asset = public.join(&url[1..]);
    fs::create_dir_all(asset.parent().unwrap())?;
    if asset.try_exists()? {
        ensure!(
            fs::read(&asset)? == js.as_bytes(),
            "Runtime asset collision at {url}"
        );
    } else {
        fs::write(asset, js)?;
    }
    let mut templates = serde_json::Map::new();
    for (name, ops) in &site.templates {
        if !name.starts_with('/') || name.contains('[') {
            let tokens = page_data::encode(ops);
            templates.insert(name.clone(), serde_json::Value::Array(tokens));
        }
    }
    let modes: std::collections::BTreeMap<_, _> = site
        .render_modes
        .iter()
        .filter(|(route, _)| route.contains('['))
        .map(|(route, mode)| (route, format!("{mode:?}").to_ascii_lowercase()))
        .collect();
    let bundle = json!({
        "version": 1, "runtime": url, "templates": templates,
        "title": site.title, "hints": site.hints, "transition_ms": site.transition_ms,
        "site_url": site.seo.site_url, "image": site.seo.image, "twitter_card": site.seo.twitter_card,
        "routes": site.routes, "layouts": site.layouts, "locales": site.locales,
        "islands": site.islands, "styles": site.styles, "route_styles": site.route_styles,
        "modes": modes,
    });
    fs::write(
        dir.join("zidren-templates.json"),
        serde_json::to_vec(&bundle)?,
    )?;
    src.push_str("#[allow(dead_code)] mod zidren_page_data {\n");
    src.push_str(include_str!("page_data.rs"));
    src.push_str("\n}\n");
    src.push_str(include_str!("page_handler.rs"));
    Ok(())
}
