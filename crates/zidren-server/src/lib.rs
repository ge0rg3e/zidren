use axum::{
    Router,
    body::Body,
    extract::State,
    http::{StatusCode, Uri, header},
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
    pub templates: Templates,
    pub routes: Vec<String>,
    pub layouts: BTreeMap<String, Vec<String>>,
    pub assets: BTreeMap<String, (String, Vec<u8>)>,
    pub styles: String,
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
        let renderer = Renderer {
            templates: &self.templates,
            params,
        };
        renderer.document_with(
            route,
            "",
            self.layouts
                .get(route)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            data,
        )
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
    pub fn page_with(&self, uri: &Uri, dev: bool, data: Result<ParamsData, String>) -> Response {
        let Some(path) = decode(uri.path()) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        if let Some((mime, bytes)) = self.assets.get(&path) {
            return (
                [
                    (header::CONTENT_TYPE, mime.as_str()),
                    (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
                ],
                Body::from(bytes.clone()),
            )
                .into_response();
        }
        let (mut status, page) = match resolve(&self.routes, &path) {
            Some((route, params)) => (
                StatusCode::OK,
                data.and_then(|data| self.render_with(route, &params, data)),
            ),
            None => (
                StatusCode::NOT_FOUND,
                self.error_page("404", "404 · Page not found"),
            ),
        };
        let html = match page {
            Ok(page) => page,
            Err(e) => {
                eprintln!("Render error: {e}");
                status = StatusCode::INTERNAL_SERVER_ERROR;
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
        let styles = &self.styles;
        let body = format!(
            r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title}</title>{icon}<style>{styles}</style></head><body>{html}</body></html>"#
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
            move |State(state): State<LiveSite>, uri: Uri| async move {
                let site = state.read().unwrap().clone();
                match site {
                    Ok(site) => site.page(&uri, dev),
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
