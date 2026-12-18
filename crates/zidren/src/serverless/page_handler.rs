fn zidren_page(method: &str, path: &str, query: &str) -> Option<vercel_runtime::Response<String>> {
    if path == "/api" || path.starts_with("/api/") || path.starts_with("/_zidren/") {
        return None;
    }
    static PAGES: std::sync::LazyLock<zidren_server::Site> = std::sync::LazyLock::new(build_pages);
    let route = zidren_router::decode(path)
        .and_then(|path| PAGES.resolve(&path))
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
            match PAGES.fragment_for(route, &params, Default::default(), &query) {
                Ok(fragment) => (200, PAGES.page_html(route, fragment)),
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
