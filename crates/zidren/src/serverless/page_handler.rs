fn load_pages() -> Option<zidren_server::Site> {
    use std::{collections::BTreeMap, fs, path::PathBuf};
    const FILE: &str = "zidren-templates.json";
    let paths = [
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|dir| dir.join(FILE))),
        Some(PathBuf::from(FILE)),
        Some(PathBuf::from("dist/vercel").join(FILE)),
    ];
    let bytes = paths
        .into_iter()
        .flatten()
        .find_map(|path| fs::read(path).ok())?;
    let mut bundle: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    if bundle["version"] != 1 {
        return None;
    }
    let mut site = zidren_server::Site::default();
    macro_rules! field {
        ($name:literal) => {
            serde_json::from_value(bundle[$name].take()).ok()?
        };
    }
    site.runtime = field!("runtime");
    site.prefetch_public = true;
    site.title = field!("title");
    site.hints = field!("hints");
    site.transition_ms = field!("transition_ms");
    site.seo.site_url = field!("site_url");
    site.seo.image = field!("image");
    site.seo.twitter_card = field!("twitter_card");
    site.routes = field!("routes");
    site.layouts = field!("layouts");
    site.locales = field!("locales");
    site.islands = field!("islands");
    site.styles = field!("styles");
    site.route_styles = field!("route_styles");
    let modes: BTreeMap<String, String> = field!("modes");
    for (route, mode) in modes {
        site.render_modes.insert(route, mode.parse().ok()?);
    }
    let templates: BTreeMap<String, Vec<serde_json::Value>> = field!("templates");
    for (name, tokens) in templates {
        site.templates
            .insert(name, zidren_page_data::decode(tokens)?);
    }
    Some(site)
}

fn zidren_page(method: &str, path: &str, query: &str) -> Option<vercel_runtime::Response<String>> {
    if path == "/api" || path.starts_with("/api/") || path.starts_with("/_zidren/") {
        return None;
    }
    static PAGES: std::sync::LazyLock<Option<zidren_server::Site>> =
        std::sync::LazyLock::new(load_pages);
    let Some(site) = PAGES.as_ref() else {
        return Some(
            vercel_runtime::Response::builder()
                .status(500)
                .body("Page bundle unavailable".into())
                .unwrap(),
        );
    };
    let route = zidren_router::decode(path)
        .and_then(|path| site.resolve(&path))
        .filter(|(route, _)| route.contains('['));
    let mut response = vercel_runtime::Response::builder()
        .header("cache-control", "no-store")
        .header("content-type", "text/html; charset=utf-8");
    let (status, html) = match route {
        None => (404, "Not found".into()),
        Some(_) if !matches!(method, "GET" | "HEAD") => {
            response = response.header("allow", "GET, HEAD");
            (405, "Method not allowed".into())
        }
        Some((route, params)) => {
            let query = zidren_runtime::Query::parse(query);
            match site.fragment_for(route, &params, Default::default(), &query) {
                Ok(fragment) => (200, site.page_html(route, fragment)),
                Err(_) => (500, "Internal server error".into()),
            }
        }
    };
    Some(
        response
            .status(status)
            .body(if method == "HEAD" {
                String::new()
            } else {
                html
            })
            .expect("valid page response"),
    )
}
