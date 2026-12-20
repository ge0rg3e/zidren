mod prerender;
pub use prerender::Prerender;
mod stream;
pub use axum;

pub fn encode_segment(value: &str) -> Option<String> {
    if value.is_empty() || matches!(value, "." | "..") || value.contains(['/', '\\', '\0']) {
        return None;
    }
    let mut result = String::new();
    for &byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(result)
}
use axum::{
    Router,
    body::Body,
    extract::State,
    http::{HeaderMap, StatusCode, Uri, header},
    response::{Html, IntoResponse, Response},
    routing::get,
};
use std::{collections::BTreeMap, sync::Arc};
pub use stream::{events, extend_router, install_routes, stream_html};
use zidren_router::{Params, decode, resolve};
pub use zidren_runtime::escape as html_text;
use zidren_runtime::{Fragment, ParamsData, Query, RenderMode, Renderer, Templates, escape};

#[derive(Default)]
pub struct Site {
    pub locales: BTreeMap<String, BTreeMap<String, String>>,
    pub title: String,
    pub seo: zidren_runtime::Seo,
    pub islands: BTreeMap<String, String>,
    pub navigation: bool,
    pub prerender: BTreeMap<String, Prerender>,
    pub hints: String,
    pub prefetch_public: bool,
    pub transition_ms: Option<u16>,
    pub render_modes: BTreeMap<String, RenderMode>,
    pub upload_routes: BTreeMap<String, std::collections::BTreeSet<String>>,
    pub http_auth: std::collections::BTreeSet<String>,
    pub auth_routes: BTreeMap<String, std::collections::BTreeSet<String>>,
    pub organization_routes: BTreeMap<String, bool>,
    pub organization_audit_routes: std::collections::BTreeSet<String>,
    pub invitation_routes: std::collections::BTreeSet<String>,
    pub passkey_routes: std::collections::BTreeSet<String>,
    pub session_routes: std::collections::BTreeSet<String>,
    pub subscription_routes: std::collections::BTreeSet<String>,
    pub plan_routes: std::collections::BTreeSet<String>,
    pub credit_routes: std::collections::BTreeSet<String>,
    pub invoice_routes: std::collections::BTreeSet<String>,
    pub dev_revision: Option<u128>,
    pub templates: Templates,
    pub routes: Vec<String>,
    pub layouts: BTreeMap<String, Vec<String>>,
    pub assets: BTreeMap<String, (String, Vec<u8>)>,
    pub asset_tags: BTreeMap<String, String>,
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
    pub fn resolve(&self, path: &str) -> Option<(&str, Params)> {
        resolve(&self.routes, path).filter(|(_, params)| {
            self.locales.is_empty()
                || params
                    .get("locale")
                    .is_none_or(|key| self.locales.contains_key(key))
        })
    }

    pub fn render(&self, route: &str, params: &Params) -> Result<String, String> {
        Ok(self.document(self.fragment(route, params, ParamsData::new())?))
    }
    fn document(&self, fragment: Fragment) -> String {
        if let Some(revision) = self.dev_revision {
            return fragment.development(self.navigation, revision);
        }
        fragment.page(
            self.runtime.as_deref(),
            self.actions_runtime.as_deref(),
            self.navigation,
        )
    }
    pub fn fragment(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
    ) -> Result<zidren_runtime::Fragment, String> {
        self.fragment_for(route, params, data, &Query::default())
    }

    pub fn fragment_for(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
        query: &Query,
    ) -> Result<Fragment, String> {
        self.render_fragment(route, params, data, query, self.dev_revision.is_some())
    }

    fn render_fragment(
        &self,
        route: &str,
        params: &Params,
        data: ParamsData,
        query: &Query,
        inspect: bool,
    ) -> Result<Fragment, String> {
        let renderer = Renderer {
            templates: &self.templates,
            params,
        };
        let locale = if self.locales.is_empty() {
            None
        } else if let Some(key) = params.get("locale") {
            Some(self.locales.get_key_value(key).ok_or("Unknown locale")?)
        } else {
            self.locales
                .get_key_value("en")
                .or_else(|| self.locales.first_key_value())
        };
        let mut fragment = renderer.render_islands(
            route,
            "",
            self.layouts
                .get(route)
                .map(Vec::as_slice)
                .unwrap_or_default(),
            data,
            self.render_modes.get(route).copied().unwrap_or_default(),
            query,
            inspect,
            locale.map(|(_, messages)| messages),
            &self.islands,
        )?;
        fragment.lang = locale.map(|(key, _)| key.clone());
        self.seo.apply(&mut fragment, &self.title, route, params);
        Ok(fragment)
    }

    pub fn page(&self, uri: &Uri, dev: bool) -> Response {
        self.page_with(uri, dev, Ok(ParamsData::new()))
    }
    pub fn request(&self, uri: &Uri, dev: bool, headers: &HeaderMap) -> Response {
        if let Some(path) = decode(uri.path())
            && let Some((mime, bytes)) = self.assets.get(&path)
        {
            let tag = self.asset_tags.get(&path);
            let fresh = tag.is_some_and(|tag| {
                headers.get_all(header::IF_NONE_MATCH).iter().any(|line| {
                    line.to_str()
                        .unwrap_or_default()
                        .split(',')
                        .any(|candidate| {
                            let value = candidate.trim();
                            value == "*" || value.strip_prefix("W/").unwrap_or(value) == tag
                        })
                })
            });
            let gzip = self.gzip.get(&path);
            let mut response = if fresh {
                let mut response = self.asset(&path, mime, Body::empty());
                *response.status_mut() = StatusCode::NOT_MODIFIED;
                response
            } else if let Some(&compressed) = gzip
                && accepts_gzip(headers)
            {
                let mut response = self.asset(&path, mime, Body::from(compressed));
                response
                    .headers_mut()
                    .insert(header::CONTENT_ENCODING, "gzip".parse().unwrap());
                response
            } else {
                self.asset(&path, mime, Body::from(bytes.clone()))
            };
            if let Some(tag) = tag
                && let Ok(value) = format!("W/{tag}").parse()
            {
                // Encoded and uncompressed responses share a weak validator.
                response.headers_mut().insert(header::ETAG, value);
            }
            if gzip.is_some() {
                response
                    .headers_mut()
                    .insert(header::VARY, "Accept-Encoding".parse().unwrap());
            }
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
        let update = dev && headers.get("x-zidren-update").is_some_and(|v| v == "1");
        if !self.navigation && !update {
            return self.page_with(uri, dev, Ok(data));
        }
        let mut response = if (update
            || headers.get("x-zidren-navigation").is_some_and(|v| v == "1"))
            && let Some(path) = decode(uri.path())
            && !self.assets.contains_key(&path)
            && let Some((route, params)) = self.resolve(&path)
        {
            if self.prerender.contains_key(&path)
                || self.render_modes.get(route) == Some(&RenderMode::Server)
            {
                return (
                    StatusCode::NO_CONTENT,
                    [("x-zidren-render", "server"), ("cache-control", "no-store")],
                )
                    .into_response();
            }
            match self.fragment_for(
                route,
                &params,
                data,
                &Query::parse(uri.query().unwrap_or_default()),
            ) {
                Ok(fragment) => {
                    let (stylesheet, inline) = self.page_styles(route);
                    let mut body = fragment.payload(&self.title);
                    body["stylesheet"] = stylesheet.into();
                    body["css"] = inline.into();
                    body["scripts"] = serde_json::json!(fragment.scripts);
                    if update {
                        body["navigation"] = self.navigation.into();
                        body["revision"] = self.dev_revision.map(|rev| rev.to_string()).into();
                    }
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
                Err(error) if update => (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
                Err(error) => self.page_with(uri, dev, Err(error)),
            }
        } else {
            self.page_with(uri, dev, Ok(data))
        };
        if self.prefetch_public && response.headers().contains_key("x-zidren-navigation") {
            response
                .headers_mut()
                .insert("x-zidren-prefetch", "1".parse().unwrap());
        }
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
        if data.is_ok()
            && let Some(page) = self.prerender.get(&path)
        {
            return page.response(self, &path);
        }
        let fallback = |code: &'static str| {
            let prefix = format!("!{code}");
            self.templates
                .keys()
                .filter_map(|k| {
                    let dir = k.strip_prefix(&prefix)?;
                    let mut parts = path.split('/');
                    dir.split('/')
                        .all(|segment| {
                            parts.next().is_some_and(|p| {
                                segment == p || (segment.starts_with('[') && !p.is_empty())
                            })
                        })
                        .then_some(k.as_str())
                })
                .max_by_key(|k| k.matches('/').count())
                .unwrap_or(code)
        };
        let (mut status, mut template, page) = match self.resolve(&path) {
            Some((route, params)) => (
                StatusCode::OK,
                route,
                data.and_then(|data| {
                    self.fragment_for(
                        route,
                        &params,
                        data,
                        &Query::parse(uri.query().unwrap_or_default()),
                    )
                }),
            ),
            None => (
                StatusCode::NOT_FOUND,
                fallback("404"),
                self.error_page(fallback("404"), "404 · Page not found"),
            ),
        };
        let page = match page {
            Ok(page) => page,
            Err(e) => {
                eprintln!("Render error: {e}");
                status = StatusCode::INTERNAL_SERVER_ERROR;
                template = fallback("500");
                if dev {
                    return development_error(&e, self.dev_revision);
                } else {
                    self.error_page(template, "500 · Internal server error")
                        .unwrap_or_else(|_| Fragment::plain("Internal server error"))
                }
            }
        };
        (status, Html(self.page_html(template, page))).into_response()
    }

    /// Assemble the same document for HTTP responses and pre-rendered pages.
    pub fn page_html(&self, template: &str, page: Fragment) -> String {
        self.page_html_with_preload(template, page, true)
    }

    /// Browsers block anonymous font preloads from opaque file origins.
    pub fn page_html_with_preload(
        &self,
        template: &str,
        page: Fragment,
        preload_fonts: bool,
    ) -> String {
        let metadata = page.metadata(&self.title);
        let lang = escape(page.lang.as_deref().unwrap_or("en"));
        let html = self.document(page);
        let icon = if self.assets.contains_key("/favicon.svg") {
            r#"<link rel="icon" href="/favicon.svg">"#
        } else {
            ""
        };
        let (stylesheet, inline) = self.page_styles(template);
        let css = stylesheet
            .and_then(|path| self.assets.get(path))
            .and_then(|(_, data)| std::str::from_utf8(data).ok())
            .unwrap_or(inline);
        // Fetch at most one local face before the body is parsed. Respect
        // custom preloads and leave remote origins alone.
        let preload = css.split("@font-face").skip(1)
            .filter_map(|block| block.split_once('}').map(|(face, _)| face))
            .flat_map(|face| face.split("url(").skip(1))
            .filter_map(|part| part.split_once(')').map(|(url, _)| url.trim().trim_matches(['\'', '"'])))
            .find(|url| url.ends_with(".woff2") && self.assets.contains_key(*url))
            .filter(|_| preload_fonts && !html.contains("as=\"font\""))
            .map(|url| format!(r#"<link rel="preload" as="font" type="font/woff2" crossorigin="anonymous" href="{}">"#, escape(url)))
            .unwrap_or_default();
        let transitions = if self.transition_ms == Some(0) {
            r#"<meta name="zidren-no-transition">"#.to_owned()
        } else if css.contains("@view-transition") {
            String::new()
        } else {
            r#"<style data-zidren-navigation>@media(prefers-reduced-motion:no-preference){@view-transition{navigation:auto}::view-transition-group(root){animation-duration:.12s}}</style>"#.replace(".12s",&format!("{}ms", self.transition_ms.unwrap_or(120)))
        };
        let router =
            self.navigation && self.render_modes.get(template) != Some(&RenderMode::Server);
        let hints = self.hints.replacen(
            "ROUTER_MODE",
            if !self.prefetch_public {
                "backend"
            } else if router {
                "yes"
            } else {
                "no"
            },
            1,
        );
        let styles = if let Some(path) = stylesheet {
            format!(r#"<link rel="stylesheet" href="{}">"#, escape(path))
        } else if inline.is_empty() {
            String::new()
        } else {
            format!("<style>{inline}</style>")
        };
        format!(
            r#"<!doctype html><html lang="{lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">{metadata}{preload}{icon}{transitions}{styles}{hints}</head><body>{html}</body></html>"#
        )
    }
    fn error_page(&self, name: &str, fallback: &str) -> Result<Fragment, String> {
        if self.templates.contains_key(name) {
            // A shared layout may read auth even when there is no request
            // context (unknown path or a failed loader). Never start a session here.
            let mut data = ParamsData::new();
            if !self.auth_routes.is_empty() {
                for (key, value) in [
                    (
                        "$auth",
                        serde_json::json!({"signed_in":false,"session":null,"sessions":[],"providers":[],
                            "mail_enabled":false,"mail_preview":false,
                            "organizations":[],"has_organization":false,"organization":null,
                            "organization_audit_log":[],"pending_invitations":[],
                            "passkeys_available":false,"passkeys":[],
                            "two_factor_available":false,"two_factor_setup":{"pending":false},
                            "recovery_codes":[]}),
                    ),
                    (
                        "form",
                        serde_json::json!({"error":"","success":"","csrf":""}),
                    ),
                ] {
                    data.insert(key.into(), zidren_runtime::Value::try_from(value)?);
                }
            }
            self.fragment(name, &Params::new(), data)
        } else {
            Ok(Fragment::plain(fallback))
        }
    }
}
pub type LiveSite = tokio::sync::watch::Sender<Result<Arc<Site>, String>>;

/// Send the latest revision immediately on (re)connect, then only on changes.
/// The watch channel coalesces rapid saves without holding on to old sites.
pub fn dev_events(state: &LiveSite) -> Response {
    use axum::response::sse::{Event, KeepAlive, Sse};
    let mut receiver = state.subscribe();
    receiver.mark_changed();
    let log = std::env::var_os("ZIDREN_DEV_CHILD");
    let stream = futures_util::stream::unfold(
        (receiver, log, None),
        |(mut receiver, log, mut previous)| async move {
            loop {
                let changed = tokio::select! {
                    result=receiver.changed()=>{result.ok()?;true},
                    _=tokio::time::sleep(std::time::Duration::from_millis(350)), if log.is_some()=>false,
                };
                if STOPPING.load(std::sync::atomic::Ordering::Acquire) {
                    return None;
                }
                let error = log
                    .as_ref()
                    .and_then(|path| std::fs::read_to_string(path).ok())
                    .filter(|s| !s.is_empty());
                if changed || error != previous {
                    previous = error;
                    break;
                }
            }
            let current = receiver.borrow_and_update();
            let data = if let Some(message) = &previous {
                serde_json::json!({"error":message})
            } else {
                match &*current {
                    Ok(site) => {
                        serde_json::json!({"revision":site.dev_revision.map(|rev|rev.to_string())})
                    }
                    Err(error) => serde_json::json!({"error":error}),
                }
            };
            drop(current);
            let event = Event::default().data(data.to_string());
            Some((
                Ok::<_, std::convert::Infallible>(event),
                (receiver, log, previous),
            ))
        },
    );
    Sse::new(stream)
        .keep_alive(KeepAlive::default())
        .into_response()
}

// A tab opened on an error has no running app to patch yet.
fn retry_script(revision: Option<u128>) -> String {
    let previous = revision.unwrap_or_default();
    format!(
        r#"<script type="module">const events=new EventSource('/_zidren/events');events.onmessage=e=>{{const item=JSON.parse(e.data);if(item.error)document.querySelector('pre').textContent=item.error;else if(item.revision!=='{previous}')location.reload()}}</script>"#
    )
}

pub fn compile_failure(message: &str, dev: bool) -> Response {
    if !dev {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    development_error(message, None)
}

/// Wait for the process termination signal used by local development and
/// production supervisors. Unix deployments also receive SIGTERM, while
/// Windows uses Ctrl+C through the portable Tokio signal API.
pub async fn shutdown_signal() {
    if std::env::var_os("ZIDREN_DEV_CHILD").is_some() {
        // EOF also arrives if the supervisor is terminated by an IDE.
        let (tx, rx) = tokio::sync::oneshot::channel();
        std::thread::spawn(move || {
            let _ = std::io::copy(&mut std::io::stdin().lock(), &mut std::io::sink());
            let _ = tx.send(());
        });
        tokio::select! { _=rx=>{}, _=termination()=>{} }
        STOPPING.store(true, std::sync::atomic::Ordering::Release);
    } else {
        termination().await
    }
}

static STOPPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
async fn termination() {
    #[cfg(unix)]
    {
        let ctrl_c = async {
            tokio::signal::ctrl_c()
                .await
                .expect("failed to install Ctrl+C handler");
        };
        let terminate = async {
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("failed to install SIGTERM handler")
                .recv()
                .await;
        };
        tokio::select! {
            _ = ctrl_c => {},
            _ = terminate => {},
        }
    }
    #[cfg(not(unix))]
    {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    }
}

fn development_error(message: &str, revision: Option<u128>) -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        [(header::CACHE_CONTROL, "no-store")],
        Html(format!(
            "<!doctype html><meta charset=utf-8>{}{}",
            diagnostic(message),
            retry_script(revision)
        )),
    )
        .into_response()
}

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
                if dev && uri.path() == "/_zidren/events" {
                    return dev_events(&state);
                }
                let site = state.borrow().clone();
                match site {
                    Ok(site) if dev && !site.auth_routes.is_empty() => development_error(
                        "Restart zidren dev to activate the authentication backend.",
                        site.dev_revision,
                    ),
                    Ok(site) => site.request(&uri, dev, &headers),
                    Err(msg) => compile_failure(&msg, dev),
                }
            },
        ))
        .with_state(site);
    axum::serve(listener, extend_router(app))
        .with_graceful_shutdown(shutdown_signal())
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_assets_revalidate_without_sending_the_body_again() {
        let mut site = Site::default();
        let path = "/logo.svg";
        site.assets
            .insert(path.into(), ("image/svg+xml".into(), vec![1]));
        site.gzip.insert(path.into(), b"compressed");
        site.asset_tags.insert(path.into(), "\"first\"".into());
        let uri = path.parse().unwrap();
        let mut headers = HeaderMap::new();
        let original = site.request(&uri, true, &headers);
        assert_eq!(original.headers()[header::ETAG], "W/\"first\"");
        headers.insert(
            header::IF_NONE_MATCH,
            "\"other\", W/\"first\"".parse().unwrap(),
        );
        headers.insert(header::ACCEPT_ENCODING, "gzip".parse().unwrap());
        let fresh = site.request(&uri, true, &headers);
        assert_eq!(fresh.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(fresh.headers()[header::VARY], "Accept-Encoding");
        site.asset_tags.insert(path.into(), "\"updated\"".into());
        let changed = site.request(&uri, true, &headers);
        assert_eq!(changed.status(), StatusCode::OK);
        assert_eq!(changed.headers()[header::CONTENT_ENCODING], "gzip");
    }

    #[test]
    fn preload_one_local_font_without_duplicating_author_hints() {
        let mut site = Site { styles: "@font-face{src:url(https://example.org/font.woff2)}@font-face{src:url('/inter.woff2')}@font-face{src:url(/bold.woff2)}".into(), ..Site::default() };
        for path in ["/inter.woff2", "/bold.woff2"] {
            site.assets
                .insert(path.into(), ("font/woff2".into(), vec![]));
        }
        let html = site.page_html("/", Fragment::plain(""));
        assert_eq!(html.matches("as=\"font\"").count(), 1);
        assert!(html.contains("crossorigin=\"anonymous\" href=\"/inter.woff2\""));
        let custom = site.page_html(
            "/",
            Fragment::plain(r#"<link rel="preload" as="font" href="/bold.woff2">"#),
        );
        assert_eq!(custom.matches("as=\"font\"").count(), 1);
    }
}
