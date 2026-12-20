#[cfg(not(target_arch = "wasm32"))]
fn page_bundle() -> Option<Vec<u8>> {
    use std::{fs, path::PathBuf};
    const FILE: &str = "zidren-templates.json";
    let paths = [
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|dir| dir.join(FILE))),
        Some(PathBuf::from(FILE)),
        Some(PathBuf::from("dist/vercel").join(FILE)),
    ];
    paths
        .into_iter()
        .flatten()
        .find_map(|path| fs::read(path).ok())
}

fn load_pages() -> Option<zidren_server::Site> {
    use std::collections::BTreeMap;
    #[cfg(target_arch = "wasm32")]
    let bytes = include_bytes!("zidren-templates.json");
    #[cfg(not(target_arch = "wasm32"))]
    let bytes = page_bundle()?;
    let mut bundle: serde_json::Value = serde_json::from_slice(bytes.as_slice()).ok()?;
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

fn render_page(method: &str, path: &str, query: &str) -> Option<(u16, String)> {
    static PAGES: std::sync::LazyLock<Option<zidren_server::Site>> =
        std::sync::LazyLock::new(load_pages);
    let Some(site) = PAGES.as_ref() else {
        return Some((500, "Page bundle unavailable".into()));
    };
    let path = zidren_router::decode(path)?;
    let (route, params) = site.resolve(&path)?;
    if !route.contains('[') {
        return None;
    }
    if !matches!(method, "GET" | "HEAD") {
        return Some((405, "Method not allowed".into()));
    }
    let query = zidren_runtime::Query::parse(query);
    Some(
        match site.fragment_for(route, &params, Default::default(), &query) {
            Ok(fragment) => (200, site.page_html(route, fragment)),
            Err(_) => (500, "Internal server error".into()),
        },
    )
}

#[cfg(not(target_arch = "wasm32"))]
fn zidren_page(method: &str, path: &str, query: &str) -> Option<vercel_runtime::Response<String>> {
    if path == "/api" || path.starts_with("/api/") || path.starts_with("/_zidren/") {
        return None;
    }
    let (status, html) =
        render_page(method, path, query).unwrap_or_else(|| (404, "Not found".into()));
    let mut response = vercel_runtime::Response::builder()
        .header("cache-control", "no-store")
        .header("content-type", "text/html; charset=utf-8");
    if status == 405 {
        response = response.header("allow", "GET, HEAD");
    }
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

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn page() -> u32 {
    let [method, path, query]: [String; 3] =
        BUFFER.with_borrow(|bytes| serde_json::from_slice(bytes).unwrap());
    let Some((status, html)) = render_page(&method, &path, &query) else {
        // Preserve the asset binding's original 404, including custom error pages.
        return 0;
    };
    BUFFER.set(html.into_bytes());
    status.into()
}
