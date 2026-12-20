//! Native Rust loaders, form actions, SQLite and session authentication.
mod api;
#[cfg(any(feature = "database", feature = "portable-auth"))]
mod credentials;
#[cfg(all(feature = "portable-auth", not(feature = "database")))]
mod portable;
#[cfg(all(feature = "portable-auth", not(feature = "database")))]
mod request_auth;
#[cfg(all(feature = "portable-auth", not(feature = "database")))]
pub use portable::User;
mod channel;
#[cfg(feature = "sql")]
mod sql;
pub use axum::response::Response as Stream;
pub use channel::Channel;
#[cfg(feature = "websocket")]
pub use channel::Socket;
pub use zidren_server::stream_html;
mod cache;
pub use api::{Api, ApiRoutes};
pub use cache::Cache;
#[cfg(feature = "database")]
mod audit;
#[cfg(feature = "database")]
mod auth;
#[cfg(feature = "database")]
mod auth_api;
#[cfg(feature = "database")]
pub use audit::Event as AuditEvent;
#[cfg(feature = "database")]
pub use auth_api::{Auth, AuthMut, Session};
#[cfg(feature = "database")]
mod db;
mod form;
#[cfg(feature = "database")]
mod storage;
pub use form::{Form, Rule, Upload};
#[cfg(feature = "database")]
pub use storage::{ImageFormat, Storage, StoredFile};
#[cfg(feature = "database")]
pub mod identity;
pub mod jobs;
pub use jobs::{Job, JobStatus, Jobs, Schedule, ScheduleStatus};
mod mail;
pub use mail::{Email, register_mail_templates};
pub use zidren_runtime::escape as escape_html;
mod middleware;
pub use middleware::{Middleware, Request};
#[cfg(feature = "database")]
mod oauth;
#[cfg(feature = "database")]
pub use oauth::AuthProvider;
#[cfg(feature = "database")]
pub mod organizations;
#[cfg(feature = "database")]
mod ownership;
#[cfg(feature = "database")]
pub use ownership::OwnershipTransfer;
#[cfg(feature = "database")]
pub mod orm;
#[cfg(feature = "database")]
mod passkeys;
#[cfg(feature = "database")]
pub use passkeys::PasskeyInfo;
#[cfg(feature = "database")]
mod recovery;
#[cfg(feature = "database")]
mod sessions;
#[cfg(feature = "database")]
mod stripe;
#[cfg(feature = "database")]
pub use stripe::invoices::{Invoice, InvoicePage};
#[cfg(feature = "database")]
pub use stripe::merchant::{Dispute, DisputeEvidence, Merchant, Refund};
#[cfg(feature = "database")]
pub use stripe::payments::Payments;
#[cfg(feature = "database")]
mod two_factor;
#[cfg(feature = "database")]
pub use auth::{Context, User};
mod transient;
pub use transient::State;
#[cfg(not(feature = "database"))]
pub use transient::{Context, serve_http};
/// HTTP-only handlers can use this type in either build.
pub type HttpContext = Context;
use axum::{
    Router,
    body::{Bytes, to_bytes},
    http::{HeaderMap, Method, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::any,
};
#[cfg(feature = "database")]
pub use db::migrate;
#[cfg(feature = "database")]
pub use orm::{Model, Orm, Page};
#[cfg(feature = "database")]
pub use rusqlite;
#[cfg(feature = "database")]
use rusqlite::OptionalExtension;
pub use serde_json::{Value as Data, json};
#[cfg(feature = "database")]
pub use sessions::ActiveSession;
use sha2::{Digest, Sha256};
#[cfg(feature = "database")]
use std::path::{Path, PathBuf};
use std::{collections::BTreeMap, sync::Arc};
#[cfg(feature = "database")]
pub use stripe::{
    CheckoutSession, PortalSession, Stripe, StripeEvent, StripeEventData, StripeMode, StripePrice,
    Subscription, SubscriptionItem, SubscriptionItems,
};
#[cfg(feature = "database")]
pub use two_factor::TwoFactorSetup;
use zidren_router::{Params, decode};
pub use zidren_runtime::Query;
use zidren_runtime::{ParamsData, RenderMode, Value, local_path};
use zidren_server::{LiveSite, Site};

pub type Result<T> = std::result::Result<T, Error>;
pub type Load = fn(&Context) -> Result<Data>;
pub type Action = fn(&mut Context, &str, &Form) -> Result<()>;
pub type Routes = BTreeMap<String, (Load, Option<Action>)>;

#[derive(Debug)]
pub enum Error {
    RateLimited,
    Fields(Params),
    Invalid(String),
    Forbidden,
    NotFound,
    BadJson,
    Internal(String),
}
pub fn invalid(msg: impl Into<String>) -> Error {
    Error::Invalid(msg.into())
}

#[cfg(feature = "database")]
impl Context {
    fn state(&self) -> Option<&State> {
        self.orm.1.as_ref()
    }
    fn can_upload(&self) -> Result<bool> {
        Ok(self.user.is_some() && !self.is_guest()?)
    }
    fn can_redirect(&self) -> bool {
        self.recovery_codes.is_empty()
    }
    fn reset_page(&self) -> bool {
        self.changed || self.organization_changed
    }
}
#[cfg(not(feature = "database"))]
use transient::finish;

impl Context {
    /// Choose a root-relative destination for a successful form action.
    pub fn redirect(&mut self, path: &str) -> Result<()> {
        self.redirect = Some(redirect_uri(path)?);
        Ok(())
    }
}

fn redirect_uri(path: &str) -> Result<Uri> {
    let bad_path = || invalid("Redirects must use a local absolute path.");
    if !local_path(path) || !path.is_ascii() {
        return Err(bad_path());
    }
    let uri: Uri = path.parse().map_err(|_| bad_path())?;
    decode(uri.path()).ok_or_else(bad_path)?;
    Ok(uri)
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
#[cfg(feature = "database")]
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

fn digest(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}

fn same_origin(headers: &HeaderMap, secure: bool) -> bool {
    if headers
        .get("sec-fetch-site")
        .is_some_and(|v| v != "same-origin" && v != "none")
    {
        return false;
    }
    headers.get(header::ORIGIN).is_none_or(|origin| {
        let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
            return false;
        };
        let scheme = if secure { "https" } else { "http" };
        origin == format!("{scheme}://{host}").as_str()
    })
}

enum Payload {
    Raw(Bytes),
    Multipart(String, String, Form),
}
impl Payload {
    fn raw(&self) -> Result<&[u8]> {
        match self {
            Self::Raw(bytes) => Ok(bytes),
            Self::Multipart(..) => Err(Error::Forbidden),
        }
    }
}

struct App {
    middleware: Option<Middleware>,
    limits: middleware::Limits,
    #[cfg(not(feature = "database"))]
    state: State,
    #[cfg(feature = "database")]
    db: PathBuf,
    #[cfg(feature = "database")]
    orm: Orm,
    routes: Routes,
    apis: ApiRoutes,
    mailer: mail::Mailer,
    #[cfg(feature = "database")]
    oauth: oauth::Providers,
    #[cfg(feature = "database")]
    auth_api: auth_api::Endpoints,
    #[cfg(feature = "database")]
    passkeys: Option<Arc<passkeys::Provider>>,
    #[cfg(feature = "database")]
    factor_key: Option<Arc<two_factor::Key>>,
    secure: bool,
    site: LiveSite,
}

impl App {
    #[allow(clippy::too_many_arguments)]
    fn handle(
        &self,
        site: &Site,
        uri: &Uri,
        headers: &HeaderMap,
        method: &Method,
        body: Payload,
        #[cfg(feature = "websocket")] upgrade: Option<axum::extract::ws::WebSocketUpgrade>,
        dev: bool,
        peer: std::net::IpAddr,
    ) -> Result<Response> {
        let Some(path) = decode(uri.path()) else {
            return Ok(StatusCode::BAD_REQUEST.into_response());
        };
        if path == "/_zidren/csrf" {
            if method != Method::GET || headers.get("x-zidren-request").is_none_or(|v| v != "1") {
                return Err(Error::Forbidden);
            }
            let ctx = self.context(Params::new(), uri, headers, false)?;
            return Ok(finish(
                api::json_response(StatusCode::OK, json!({"csrf":ctx.csrf()})),
                &ctx,
                self.secure,
            ));
        }
        #[cfg(feature = "database")]
        if let Some(route) = path.strip_prefix("/_zidren/auth/") {
            if let Some(endpoint) = self.auth_api.endpoint(route) {
                return Ok(
                    endpoint.respond(method, headers, body.raw()?, self.secure, |write| {
                        self.context(Params::new(), uri, headers, write)
                    }),
                );
            }
            return self.oauth.handle(route, method, headers, self.secure, || {
                self.context(Params::new(), uri, headers, false)
            });
        }
        #[cfg(not(feature = "database"))]
        if path.starts_with("/_zidren/auth/") || path.starts_with("/_zidren/files/") {
            return Err(Error::NotFound);
        }
        let matched = site
            .resolve(&path)
            .filter(|_| !site.assets.contains_key(&path));
        let start = |route: &str, params, write| {
            #[cfg(feature = "database")]
            let ctx = if self
                .apis
                .get(route)
                .is_some_and(|api| api.is_webhook(method))
            {
                Context::without_session(
                    self.connection()?,
                    self.orm.clone(),
                    params,
                    Query::default(),
                    self.mailer.clone(),
                    self.oauth.public.clone(),
                )?
            } else {
                self.context(params, uri, headers, write)?
            };
            #[cfg(not(feature = "database"))]
            let ctx = self.context(params, uri, headers, write)?;
            if let Some(guard) = self.middleware {
                guard(
                    &ctx,
                    &Request {
                        method,
                        path: &path,
                        route,
                        headers,
                        peer,
                        limits: &self.limits,
                    },
                )?;
            }
            Ok(ctx)
        };
        #[cfg(feature = "database")]
        if let Some(id) = path.strip_prefix("/_zidren/files/") {
            if method != Method::GET && method != Method::HEAD {
                return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
            }
            storage::validate(id)?;
            let ctx = start("/_zidren/files/:id", Params::new(), false)?;
            return Ok(finish(
                storage::download(&ctx, id, method)?,
                &ctx,
                self.secure,
            ));
        }
        if let Some((route, params)) = &matched
            && let Some(api) = self.apis.get(*route)
        {
            if method == Method::GET {
                #[cfg(feature = "websocket")]
                if let Some(handler) = api.socket {
                    let Some(ws) = upgrade else {
                        return Ok(StatusCode::UPGRADE_REQUIRED.into_response());
                    };
                    let ctx = start(route, params.clone(), false)?;
                    return Ok(finish(handler(&ctx)?.upgrade(ws), &ctx, self.secure));
                }
                if let Some(handler) = api.streaming {
                    let ctx = start(route, params.clone(), false)?;
                    return Ok(finish(handler(&ctx)?, &ctx, self.secure));
                }
            }
            return Ok(
                api.respond(method, headers, body.raw()?, self.secure, |write| {
                    start(route, params.clone(), write)
                }),
            );
        }
        let post = method == Method::POST;
        if !post && method != Method::GET && method != Method::HEAD {
            return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
        }
        let Some((route, params)) = matched.filter(|(route, _)| {
            self.middleware.is_some()
                || self.routes.contains_key(*route)
                || site.auth_routes.contains_key(*route)
        }) else {
            return Ok(if post {
                StatusCode::METHOD_NOT_ALLOWED.into_response()
            } else {
                site.request(uri, dev, headers)
            });
        };
        // A server-only destination needs a document request. Let that request
        // run its loader and consume any one-time notice.
        if !post
            && site.navigation
            && site.render_modes.get(route) == Some(&RenderMode::Server)
            && headers.get("x-zidren-navigation").is_some_and(|v| v == "1")
        {
            return Ok(site.request(uri, dev, headers));
        }
        let handlers = self.routes.get(route);
        let auth = site.auth_routes.get(route);
        let mut ctx = start(route, params, post)?;
        let mut validation_error = None;
        let mut field_errors = Params::new();
        if post {
            let action = handlers.and_then(|(_, action)| *action);
            if action.is_none() && auth.is_none_or(|allowed| allowed.is_empty()) {
                return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
            }
            let (csrf, action_name, form) = match body {
                Payload::Multipart(csrf, name, form) => {
                    if !site
                        .upload_routes
                        .get(route)
                        .is_some_and(|allowed| allowed.contains(&name))
                        || !ctx.can_upload()?
                    {
                        return Err(Error::Forbidden);
                    }
                    (csrf, name, form)
                }
                Payload::Raw(body) => {
                    if !headers
                        .get(header::CONTENT_TYPE)
                        .and_then(|s| s.to_str().ok())
                        .is_some_and(|v| {
                            v.split(';').next() == Some("application/x-www-form-urlencoded")
                        })
                    {
                        return Ok(StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response());
                    }
                    let Some(decoded) = Form::decode(&body) else {
                        return Ok(StatusCode::BAD_REQUEST.into_response());
                    };
                    if site
                        .upload_routes
                        .get(route)
                        .is_some_and(|allowed| allowed.contains(&decoded.1))
                    {
                        return Ok(StatusCode::UNSUPPORTED_MEDIA_TYPE.into_response());
                    }
                    decoded
                }
            };
            if csrf != ctx.csrf() {
                return Err(Error::Forbidden);
            }
            #[cfg(feature = "database")]
            let result = if action_name.starts_with("stripe.") {
                if !auth.is_some_and(|allowed| allowed.contains(&action_name))
                    || !same_origin(headers, self.secure)
                {
                    return Err(Error::Forbidden);
                }
                match stripe::submit(&ctx, &action_name, &form) {
                    Ok(Some(url)) => {
                        let response = if headers.get("x-zidren-action").is_some_and(|v| v == "1") {
                            api::json_response(StatusCode::OK, json!({"stripe_url":url}))
                        } else {
                            (StatusCode::SEE_OTHER, [(header::LOCATION, url)]).into_response()
                        };
                        return Ok(finish(response, &ctx, self.secure));
                    }
                    Ok(None) => Ok(()),
                    Err(e) => Err(e),
                }
            } else if action_name.starts_with("auth.") {
                if !auth.is_some_and(|allowed| allowed.contains(&action_name))
                    || !same_origin(headers, self.secure)
                {
                    return Err(Error::Forbidden);
                }
                if matches!(
                    action_name.as_str(),
                    "auth.register_passkey" | "auth.sign_in_passkey"
                ) {
                    let enhanced = headers.get("x-zidren-action").is_some_and(|v| v == "1");
                    if !enhanced {
                        Err(invalid("Passkeys require the Zidren browser runtime."))
                    } else {
                        match passkeys::submit(&mut ctx, &action_name, &form) {
                            Ok(Some(options)) => {
                                let response = (
                                    [(header::CONTENT_TYPE, "application/json")],
                                    json!({"passkey": options}).to_string(),
                                )
                                    .into_response();
                                return Ok(finish(response, &ctx, self.secure));
                            }
                            Ok(None) => Ok(()),
                            Err(e) => Err(e),
                        }
                    }
                } else {
                    auth_api::submit(&mut ctx, &action_name, &form)
                }
            } else {
                action.ok_or(Error::Forbidden)?(&mut ctx, &action_name, &form)
            };
            #[cfg(not(feature = "database"))]
            let result = if action_name.starts_with("auth.") || action_name.starts_with("stripe.") {
                return Err(Error::Forbidden);
            } else {
                action.ok_or(Error::Forbidden)?(&mut ctx, &action_name, &form)
            };
            match result {
                Ok(()) => (),
                Err(Error::Invalid(s)) => validation_error = Some(s),
                Err(Error::Fields(errors)) => {
                    field_errors = errors;
                    validation_error = Some("Check the highlighted fields.".into());
                }
                Err(e) => return Err(e),
            }
        }
        let enhanced = post && headers.get("x-zidren-action").is_some_and(|v| v == "1");
        let response = if post
            && validation_error.is_none()
            && ctx.can_redirect()
            && (!enhanced || ctx.redirect.is_some())
        {
            let destination = ctx.redirect.as_ref().unwrap_or(uri);
            if !ctx.notice.is_empty() {
                let target = decode(destination.path()).ok_or(Error::Forbidden)?;
                #[cfg(not(feature = "database"))]
                ctx.save_notice(&target)?;
                #[cfg(feature = "database")]
                ctx.identity().execute(
                    "INSERT OR REPLACE INTO zidren_notices VALUES(?1,?2,?3)",
                    rusqlite::params![digest(&ctx.token), target, ctx.notice],
                )?;
            }
            let mut dest = format!("/{}", destination.path().trim_start_matches('/'));
            if let Some(query) = destination.query() {
                dest.push('?');
                dest.push_str(query);
            }
            if enhanced {
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    json!({"redirect":dest}).to_string(),
                )
                    .into_response()
            } else {
                (StatusCode::SEE_OTHER, [(header::LOCATION, dest)]).into_response()
            }
        } else {
            if !post {
                #[cfg(not(feature = "database"))]
                {
                    ctx.notice = ctx.take_notice(&path)?;
                }
                #[cfg(feature = "database")]
                {
                    ctx.notice = ctx
                    .identity()
                    .query_row(
                        "DELETE FROM zidren_notices WHERE session=?1 AND path=?2 RETURNING message",
                        rusqlite::params![digest(&ctx.token), path],
                        |r| r.get(0),
                    )
                    .optional()?
                    .unwrap_or_default();
                }
            }
            let mut data = ParamsData::new();
            if let Some((load, _)) = handlers {
                data.insert(
                    "data".into(),
                    Value::try_from(load(&ctx)?).map_err(Error::Internal)?,
                );
            }
            #[cfg(feature = "database")]
            if auth.is_some() {
                let session = ctx.auth().get_session()?;
                let mut public = json!({
                    "signed_in": session.is_some(),
                    "session": session,
                    "passkeys_available": ctx.passkeys.is_some(),
                    "two_factor_available": ctx.factor_key.is_some(),
                    "recovery_codes": ctx.recovery_codes,
                    "providers": ctx.auth().providers(),
                    "mail_enabled": ctx.mail_enabled(),
                    "mail_preview": ctx.mail_preview()
                });
                if let Some(details) = site.organization_routes.get(route) {
                    organizations::render(
                        &ctx,
                        &mut public,
                        *details,
                        site.organization_audit_routes.contains(route),
                    )?;
                }
                if site.invitation_routes.contains(route) {
                    public["pending_invitations"] = json!(ctx.auth().pending_invitations()?);
                }
                if site.passkey_routes.contains(route) {
                    public["passkeys"] = json!(ctx.auth().list_passkeys()?);
                }
                if site.subscription_routes.contains(route) {
                    public["subscriptions"] = if ctx.user.is_some()
                        && !ctx.is_guest()?
                        && std::env::var_os("STRIPE_SECRET_KEY").is_some()
                    {
                        json!(ctx.stripe().subscriptions()?)
                    } else {
                        json!([])
                    };
                }
                if site.invoice_routes.contains(route) {
                    public["invoices"] = if ctx.user.is_some()
                        && !ctx.is_guest()?
                        && std::env::var_os("STRIPE_SECRET_KEY").is_some()
                    {
                        json!(ctx.stripe().invoices(10, None)?.data)
                    } else {
                        json!([])
                    };
                }
                if site.credit_routes.contains(route) {
                    public["credits"] = json!(ctx.payments().credits()?);
                }
                if site.plan_routes.contains(route) {
                    public["plans"] = json!(ctx.payments().plans()?);
                }
                if site.session_routes.contains(route) {
                    public["sessions"] = json!(ctx.auth().list_sessions()?);
                }
                let setup =
                    if auth.is_some_and(|actions| actions.contains("auth.confirm_two_factor")) {
                        ctx.auth().two_factor_setup()?
                    } else {
                        None
                    };
                public["two_factor_setup"] = json!(setup.unwrap_or_default());
                data.insert(
                    "$auth".into(),
                    Value::try_from(public).map_err(Error::Internal)?,
                );
            }
            let message = validation_error.as_deref().unwrap_or_default();
            #[allow(unused_mut)]
            let mut form = json!({"error":message,"errors":field_errors,"csrf":ctx.csrf(),"success":ctx.notice});
            #[cfg(feature = "database")]
            if auth.is_some_and(|actions| actions.iter().any(|name| name.starts_with("stripe."))) {
                form["payment_attempt"] = json!(auth::random_token());
            }
            data.insert(
                "form".into(),
                Value::try_from(form).map_err(Error::Internal)?,
            );
            let mut r = if enhanced {
                let fragment = site
                    .fragment_for(route, &ctx.params, data, &ctx.query)
                    .map_err(Error::Internal)?;
                let mut payload = fragment.payload(&site.title);
                // Drafts and client state must not carry over to another organization.
                payload["reset"] = ctx.reset_page().into();
                (
                    [(header::CONTENT_TYPE, "application/json")],
                    payload.to_string(),
                )
                    .into_response()
            } else if post {
                site.page_with(uri, dev, Ok(data))
            } else {
                site.route_response(uri, dev, headers, data)
            };
            if validation_error.is_some() && r.status().is_success() {
                *r.status_mut() = StatusCode::UNPROCESSABLE_ENTITY
            }
            r
        };
        Ok(finish(response, &ctx, self.secure))
    }

    #[cfg(feature = "database")]
    fn connection(&self) -> Result<rusqlite::Connection> {
        if self.orm.unified()? {
            Ok(rusqlite::Connection::open_in_memory()?)
        } else {
            db::open(&self.db)
        }
    }

    #[cfg(feature = "database")]
    fn context(
        &self,
        params: Params,
        uri: &Uri,
        headers: &HeaderMap,
        write: bool,
    ) -> Result<Context> {
        let token = session_cookie(headers, self.secure);
        if write
            && (token.is_none()
                || headers
                    .get("sec-fetch-site")
                    .is_some_and(|s| s == "cross-site"))
        {
            return Err(Error::Forbidden);
        }
        let query = Query::parse(uri.query().unwrap_or_default());
        let mut ctx = Context::start(
            self.connection()?,
            self.orm.clone(),
            params,
            query,
            token,
            self.mailer.clone(),
            self.oauth.public.clone(),
        )?;
        ctx.device = sessions::device_label(headers);
        ctx.passkeys = self
            .passkeys
            .as_ref()
            .filter(|p| p.accepts(headers, write))
            .cloned();
        ctx.factor_key = self.factor_key.clone();
        Ok(ctx)
    }
}

#[cfg(feature = "database")]
fn session_cookie(headers: &HeaderMap, secure: bool) -> Option<&str> {
    let name = cookie_name(secure);
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}

#[cfg(feature = "database")]
fn cookie_name(secure: bool) -> &'static str {
    if secure {
        "__Host-zidren"
    } else {
        "zidren_session"
    }
}

#[cfg(feature = "database")]
fn finish(mut response: Response, ctx: &Context, secure: bool) -> Response {
    let name = cookie_name(secure);
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    response
        .headers_mut()
        .insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
    if ctx.changed {
        let secure = if secure { "; Secure" } else { "" };
        let age = if ctx.user.is_some() {
            sessions::LIFETIME
        } else {
            3600
        };
        let cookie = format!(
            "{name}={}; Path=/; Max-Age={age}; HttpOnly; SameSite=Lax{secure}",
            ctx.token
        );
        response
            .headers_mut()
            .insert(header::SET_COOKIE, cookie.parse().unwrap());
    }
    response
}

#[cfg(feature = "database")]
pub async fn serve(
    site: LiveSite,
    addr: &str,
    dev: bool,
    db: PathBuf,
    routes: Routes,
) -> std::io::Result<()> {
    serve_with_api(site, addr, dev, db, routes, ApiRoutes::new()).await
}

#[cfg(feature = "database")]
pub async fn serve_with_api(
    site: LiveSite,
    addr: &str,
    dev: bool,
    db: PathBuf,
    routes: Routes,
    apis: ApiRoutes,
) -> std::io::Result<()> {
    let orm = Orm::from_env(&db).await.map_err(std::io::Error::other)?;
    serve_with_orm(site, addr, dev, db, routes, apis, orm).await
}

#[cfg(feature = "database")]
pub async fn serve_with_orm(
    site: LiveSite,
    addr: &str,
    dev: bool,
    db: PathBuf,
    routes: Routes,
    apis: ApiRoutes,
    orm: Orm,
) -> std::io::Result<()> {
    serve_app(site, addr, dev, db, routes, apis, orm, None).await
}

#[cfg(feature = "database")]
#[allow(clippy::too_many_arguments)]
pub async fn serve_app(
    site: LiveSite,
    addr: &str,
    dev: bool,
    db: PathBuf,
    routes: Routes,
    apis: ApiRoutes,
    orm: Orm,
    middleware: Option<Middleware>,
) -> std::io::Result<()> {
    let secure = std::env::var("ZIDREN_HTTPS").is_ok_and(|s| s == "1");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    if !secure && !listener.local_addr()?.ip().is_loopback() {
        return Err(std::io::Error::other(
            "Bind to loopback or configure HTTPS and set ZIDREN_HTTPS=1",
        ));
    }
    let local_setup = dev
        && listener.local_addr()?.ip().is_loopback()
        && site.borrow().as_ref().is_ok_and(|s| {
            s.auth_routes
                .values()
                .any(|a| a.contains("auth.begin_two_factor"))
        });
    let factor_key = {
        let path = db.clone();
        let storage = orm.clone();
        tokio::task::spawn_blocking(move || {
            two_factor::configure(
                &path,
                local_setup && !storage.unified().map_err(std::io::Error::other)?,
                &storage,
            )
        })
        .await
        .map_err(std::io::Error::other)??
    };
    let app = Arc::new(App {
        middleware,
        limits: middleware::Limits::default(),
        passkeys: passkeys::configure(listener.local_addr()?, secure, dev)?,
        factor_key,
        db,
        orm,
        routes,
        apis,
        mailer: mail::Mailer::configure(dev, listener.local_addr()?.ip().is_loopback())?,
        oauth: oauth::Providers::configure(secure).await?,
        auth_api: auth_api::Endpoints::configure()?,
        secure,
        site,
    });
    let mailer = app.mailer.clone();
    let result = listen(app, listener, dev).await;
    mailer.shutdown();
    result
}

async fn listen(
    app: Arc<App>,
    listener: tokio::net::TcpListener,
    dev: bool,
) -> std::io::Result<()> {
    let limit = Arc::new(tokio::sync::Semaphore::new(8));
    let uploads = Arc::new(tokio::sync::Semaphore::new(4));
    let handle = move |axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<
        std::net::SocketAddr,
    >,
                       uri: Uri,
                       method: Method,
                       headers: HeaderMap,
                       request: axum::extract::Request| {
        let uploads = uploads.clone();
        let app = Arc::clone(&app);
        let limit = limit.clone();
        async move {
            if dev
                && method == Method::GET
                && peer.ip().is_loopback()
                && matches!(app.mailer, mail::Mailer::Preview(_))
                && let Some(name) = uri.path().strip_prefix("/_zidren/mail/")
            {
                let name = name.to_owned();
                let Ok(permit) = limit.try_acquire_owned() else {
                    return StatusCode::SERVICE_UNAVAILABLE.into_response();
                };
                return tokio::task::spawn_blocking(move || {
                    let _permit = permit;
                    mail::preview_template(&name)
                })
                .await
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
            }
            if dev && method == Method::GET && uri.path() == "/_zidren/events" {
                return zidren_server::dev_events(&app.site);
            }
            let site = match app.site.borrow().clone() {
                Ok(s) => s,
                Err(e) => return zidren_server::compile_failure(&e, dev),
            };
            #[cfg(not(feature = "database"))]
            if !site.auth_routes.is_empty() || !site.upload_routes.is_empty() {
                return zidren_server::compile_failure(
                    "Authentication, payments and uploads need database state. Restart zidren dev.",
                    dev,
                );
            }
            let route = decode(uri.path()).and_then(|path| site.resolve(&path).map(|(r, _)| r));
            let (_parts, body) = request.into_parts();
            #[cfg(feature = "websocket")]
            let upgrade = if method == Method::GET
                && route.is_some_and(|r| app.apis.get(r).is_some_and(|api| api.socket.is_some()))
            {
                use axum::extract::{FromRequestParts, ws::WebSocketUpgrade};
                if !headers.contains_key(header::ORIGIN) || !same_origin(&headers, app.secure) {
                    return StatusCode::FORBIDDEN.into_response();
                }
                let mut parts = _parts;
                match WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
                    Ok(ws) => Some(ws),
                    Err(e) => return e.into_response(),
                }
            } else {
                None
            };
            let content = headers
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default();
            let multipart = method == Method::POST
                && content
                    .split(';')
                    .next()
                    .is_some_and(|m| m.trim().eq_ignore_ascii_case("multipart/form-data"))
                && route.is_some_and(|r| {
                    site.upload_routes.contains_key(r)
                        && app.routes.get(r).is_some_and(|(_, a)| a.is_some())
                        && !app.apis.contains_key(r)
                });
            let _slot;
            let body = if multipart {
                if !same_origin(&headers, app.secure) || !headers.contains_key(header::COOKIE) {
                    return StatusCode::FORBIDDEN.into_response();
                }
                let Ok(boundary) = multer::parse_boundary(content) else {
                    return StatusCode::BAD_REQUEST.into_response();
                };
                let Ok(slot) = uploads.try_acquire_owned() else {
                    return StatusCode::SERVICE_UNAVAILABLE.into_response();
                };
                _slot = slot;
                let bytes = match tokio::time::timeout(
                    std::time::Duration::from_secs(60),
                    to_bytes(body, form::MAX_BODY),
                )
                .await
                {
                    Err(_) => return StatusCode::REQUEST_TIMEOUT.into_response(),
                    Ok(Err(_)) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
                    Ok(Ok(bytes)) => bytes,
                };
                match Form::multipart(bytes, boundary).await {
                    Ok((csrf, name, form)) => Payload::Multipart(csrf, name, form),
                    Err(status) => return status.into_response(),
                }
            } else {
                match to_bytes(body, 64 * 1024).await {
                    Ok(bytes) => Payload::Raw(bytes),
                    Err(_) if route.is_some_and(|r| app.apis.contains_key(r)) => {
                        return api::error(
                            StatusCode::PAYLOAD_TOO_LARGE,
                            "Cannot read body. Maximum size is 64 KiB.",
                        );
                    }
                    Err(_) => return StatusCode::PAYLOAD_TOO_LARGE.into_response(),
                }
            };
            let Ok(permit) = limit.try_acquire_owned() else {
                return StatusCode::SERVICE_UNAVAILABLE.into_response();
            };
            tokio::task::spawn_blocking(move || {
                let _permit = permit;
                match app.handle(
                    &site,
                    &uri,
                    &headers,
                    &method,
                    body,
                    #[cfg(feature = "websocket")]
                    upgrade,
                    dev,
                    peer.ip(),
                ) {
                    Ok(response) => response,
                    Err(Error::RateLimited) => StatusCode::TOO_MANY_REQUESTS.into_response(),
                    Err(Error::Forbidden) => StatusCode::FORBIDDEN.into_response(),
                    Err(Error::NotFound) => StatusCode::NOT_FOUND.into_response(),
                    Err(Error::BadJson) => StatusCode::BAD_REQUEST.into_response(),
                    Err(e) => site.page_with(&uri, dev, Err(e.to_string())),
                }
            })
            .await
            .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
        }
    };
    let router = zidren_server::extend_router(Router::new().fallback(any(handle)));
    println!("Zidren listening on http://{}", listener.local_addr()?);
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .with_graceful_shutdown(zidren_server::shutdown_signal())
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redirects_preserve_encoded_local_urls_and_reject_ambiguous_paths() {
        let destination = "/projects/caf%C3%A9/?tag=a%2Fb&tag=b+%26+c";
        assert_eq!(redirect_uri(destination).unwrap().to_string(), destination);
        for path in [
            "https://example.org",
            "//example.org",
            "projects",
            "/\\example.org",
            "/a/..//example.org",
            "/%2e%2e/notes",
            "/%2Fexample.org",
            "/%5Cexample.org",
            "/bad\r\nheader",
            "/project name",
            "/notes#draft",
        ] {
            assert!(
                matches!(redirect_uri(path), Err(Error::Invalid(_))),
                "{path:?}"
            );
        }
    }
}
