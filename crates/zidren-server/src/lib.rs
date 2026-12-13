use axum::{
    Router,
    body::Body,
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};
use zidren_router::{Params, decode, resolve};
use zidren_runtime::{ParamsData, Renderer, Templates, escape};

#[derive(Default)]
pub struct Site {
    pub title: String,
    pub navigation: bool,
    pub templates: Templates,
    pub routes: Vec<String>,
    pub layouts: BTreeMap<String, Vec<String>>,
    pub assets: BTreeMap<String, (String, Vec<u8>)>,
    pub gzip: BTreeMap<String, &'static [u8]>,
    pub styles: String,
    pub route_styles: BTreeMap<String, String>,
    pub route_stylesheets: BTreeMap<String, String>,
    pub immutable_assets: std::collections::BTreeSet<String>,
    pub runtime: Option<String>,
    pub actions_runtime: Option<String>,
    pub stylesheet: Option<String>,
}
fn accepts_gzip(headers: &HeaderMap) -> bool {
    for line in headers.get_all(header::ACCEPT_ENCODING) {
        for encoding in line.to_str().unwrap_or_default().split(',') {
            let mut pieces = encoding.split(';');
            if pieces.next().unwrap().trim().eq_ignore_ascii_case("gzip") {
                return pieces.all(|param| {
                    param.trim().split_once('=').is_some_and(|(key, value)| {
                        key.trim().eq_ignore_ascii_case("q")
                            && value
                                .trim()
                                .parse::<f32>()
                                .is_ok_and(|q| q > 0.0 && q <= 1.0)
                    })
                });
            }
        }
    }
    false
}

impl Site {
    pub fn render(&self, route: &str, params: &Params) -> Result<String, String> {
        self.render_with(route, params, ParamsData::new())
    }
    fn render_with(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
    ) -> Result<String, String> {
        Ok(self.fragment(route, params, data)?.page(
            self.runtime.as_deref(),
            self.actions_runtime.as_deref(),
            self.navigation,
        ))
    }
    pub fn fragment(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
    ) -> Result<zidren_runtime::Fragment, String> {
        let renderer = Renderer {
            templates: &self.templates,
            params,
        };
        renderer.fragment_with(
            route,
            "",
            self.layouts
                .get(route)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            data,
        )
    }

    pub fn page(&self, uri: &Uri, dev: bool) -> Response {
        self.page_with(uri, dev, Ok(ParamsData::new()))
    }
    pub fn request(&self, uri: &Uri, dev: bool, headers: &HeaderMap) -> Response {
        if let Some(path) = decode(uri.path())
            && let Some(&gzip) = self.gzip.get(&path)
            && let Some((mime, _)) = self.assets.get(&path)
        {
            let mut response = if accepts_gzip(headers) {
                let mut r = self.asset(&path, mime, Body::from(gzip));
                r.headers_mut()
                    .insert(header::CONTENT_ENCODING, "gzip".parse().unwrap());
                r
            } else {
                self.page(uri, dev)
            };
            response
                .headers_mut()
                .insert(header::VARY, "Accept-Encoding".parse().unwrap());
            return response;
        }
        self.route_response(uri, dev, headers, ParamsData::new())
    }

    /// The browser requests a fragment only on a client-side navigation.
    /// Full loads, error pages and assets keep the native document response.
    pub fn route_response(
        &self,
        uri: &Uri,
        dev: bool,
        headers: &HeaderMap,
        data: ParamsData,
    ) -> Response {
        if !self.navigation {
            return self.page_with(uri, dev, Ok(data));
        }
        let mut response = if headers.get("x-zidren-navigation").is_some_and(|v| v == "1")
            && let Some(path) = decode(uri.path())
            && !self.assets.contains_key(&path)
            && let Some((route, params)) = resolve(&self.routes, &path)
        {
            match self.fragment(route, &params, data) {
                Ok(fragment) => {
                    let (stylesheet, inline) = self.page_styles(route);
                    let body = serde_json::json!({
                        "html":fragment.html,"program":fragment.program,"title":self.title,
                        "stylesheet":stylesheet,"css":inline,
                    });
                    (
                        [
                            (header::CONTENT_TYPE, "application/json"),
                            (header::CACHE_CONTROL, "private, no-store"),
                            (header::HeaderName::from_static("x-zidren-navigation"), "1"),
                        ],
                        body.to_string(),
                    )
                        .into_response()
                }
                Err(error) => self.page_with(uri, dev, Err(error)),
            }
        } else {
            self.page_with(uri, dev, Ok(data))
        };
        response
            .headers_mut()
            .append(header::VARY, "X-Zidren-Navigation".parse().unwrap());
        response
    }

    fn page_styles(&self, template: &str) -> (Option<&str>, &str) {
        let stylesheet = self
            .route_stylesheets
            .get(template)
            .or(self.stylesheet.as_ref());
        let inline = self.route_styles.get(template).unwrap_or(&self.styles);
        (stylesheet.map(String::as_str), inline)
    }

    fn asset(&self, path: &str, mime: &str, body: Body) -> Response {
        let immutable = self.immutable_assets.contains(path)
            || [&self.runtime, &self.actions_runtime, &self.stylesheet]
                .into_iter()
                .flatten()
                .any(|url| url == path);
        let cache = if immutable {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        (
            [
                (header::CACHE_CONTROL, cache),
                (header::CONTENT_TYPE, mime),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            body,
        )
            .into_response()
    }

    pub fn page_with(&self, uri: &Uri, dev: bool, data: Result<ParamsData, String>) -> Response {
        let Some(path) = decode(uri.path()) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        if let Some((mime, bytes)) = self.assets.get(&path) {
            return self.asset(&path, mime, Body::from(bytes.clone()));
        }
        let (mut status, mut template, page) = match resolve(&self.routes, &path) {
            Some((route, params)) => (
                StatusCode::OK,
                route,
                data.and_then(|data| self.render_with(route, &params, data)),
            ),
            None => (
                StatusCode::NOT_FOUND,
                "404",
                self.error_page("404", "404 · Page not found"),
            ),
        };
        let html = match page {
            Ok(page) => page,
            Err(e) => {
                eprintln!("Render error: {e}");
                status = StatusCode::INTERNAL_SERVER_ERROR;
                template = "500";
                if dev {
                    diagnostic(&e)
                } else {
                    self.error_page("500", "500 · Internal server error")
                        .unwrap_or_else(|_| "Internal server error".into())
                }
            }
        };
        let title = escape(&self.title);
        let icon = if self.assets.contains_key("/favicon.svg") {
            r#"<link rel="icon" href="/favicon.svg">"#
        } else {
            ""
        };
        let (stylesheet, inline) = self.page_styles(template);
        let styles = if let Some(path) = stylesheet {
            format!(r#"<link rel="stylesheet" href="{}">"#, escape(path))
        } else if inline.is_empty() {
            String::new()
        } else {
            format!("<style>{inline}</style>")
        };
        let body = format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>{icon}{styles}</head><body>{html}</body></html>"#
        );
        (status, Html(body)).into_response()
    }
    fn error_page(&self, name: &str, fallback: &str) -> Result<String, String> {
        if self.templates.contains_key(name) {
            self.render(name, &Params::new())
        } else {
            Ok(fallback.to_owned())
        }
    }
}
pub type LiveSite = Arc<RwLock<Result<Arc<Site>, String>>>;

fn diagnostic(e: &str) -> String {
    format!(
        "<main style=\"padding:3rem;font:16px monospace\"><h1>Zidren · Development error</h1><pre style=\"white-space:pre-wrap\">{}</pre></main>",
        escape(e)
    )
}

pub async fn serve(site: LiveSite, addr: &str, dev: bool) -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("Zidren listening on http://{}", listener.local_addr()?);
    let app = Router::new()
        .fallback(get(
            move |State(state): State<LiveSite>, uri: Uri, headers: HeaderMap| async move {
                let site = state.read().unwrap().clone();
                match site {
                    Ok(site) => site.request(&uri, dev, &headers),
                    Err(msg) => (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Html(if dev {
                            diagnostic(&msg)
                        } else {
                            "Internal server error".into()
                        }),
                    )
                        .into_response(),
                }
            },
        ))
        .with_state(site);
    axum::serve(listener, app).await
}
