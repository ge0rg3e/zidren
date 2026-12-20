//! HTTP context for apps that do not link a database driver.
use super::*;
use rand_core::{OsRng, RngCore};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(feature = "redis")]
mod remote;

pub(crate) fn random_token() -> String {
    let mut bytes = [0; 32];
    OsRng.fill_bytes(&mut bytes);
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64
}

#[cfg(not(feature = "database"))]
pub struct Context {
    #[cfg(feature = "portable-auth")]
    pub(crate) session: crate::request_auth::RequestAuth,
    pub params: Params,
    pub query: Query,
    pub(crate) state: State,
    pub(super) mailer: mail::Mailer,
    token: String,
    changed: bool,
    pub(super) notice: String,
    pub(super) redirect: Option<Uri>,
}

#[derive(Default)]
struct Memory {
    values: Mutex<BTreeMap<String, (i64, String)>>,
    queue: Mutex<jobs::queue::Queue>,
}

#[derive(Clone, Default)]
pub struct State {
    memory: Arc<Memory>,
    #[cfg(feature = "redis")]
    redis: Option<Arc<remote::Store>>,
}

impl State {
    pub(super) fn driver(&self) -> &'static str {
        #[cfg(feature = "redis")]
        if self.redis.is_some() {
            return "redis";
        }
        "memory"
    }

    pub fn memory() -> Self {
        Self::default()
    }

    #[cfg(feature = "redis")]
    pub fn redis() -> Result<Self> {
        Ok(Self {
            redis: Some(Arc::new(remote::Store::connect()?)),
            ..Self::default()
        })
    }

    pub(crate) fn queue<T>(
        &self,
        f: impl Fn(&mut jobs::queue::Queue, i64) -> Result<T>,
    ) -> Result<T> {
        #[cfg(feature = "redis")]
        if let Some(store) = &self.redis {
            return store.queue(f);
        }
        let mut queue = self
            .memory
            .queue
            .lock()
            .map_err(|_| Error::Internal("Queue unavailable.".into()))?;
        f(&mut queue, now())
    }

    pub(crate) fn put(&self, key: &str, value: &str, ttl: i64) -> Result<()> {
        #[cfg(feature = "redis")]
        if let Some(store) = &self.redis {
            return store.put(key, value, ttl);
        }
        let mut values = self
            .memory
            .values
            .lock()
            .map_err(|_| Error::Internal("Cache unavailable.".into()))?;
        let now = now();
        if values.len() >= 4096 && !values.contains_key(key) {
            values.retain(|_, (until, _)| *until > now);
            if values.len() >= 4096 {
                return Err(Error::RateLimited);
            }
        }
        values.insert(key.to_owned(), (now + ttl, value.to_owned()));
        Ok(())
    }

    pub(crate) fn read(&self, key: &str, remove: bool) -> Result<Option<String>> {
        #[cfg(feature = "redis")]
        if let Some(store) = &self.redis {
            return store.read(key, remove);
        }
        let mut values = self
            .memory
            .values
            .lock()
            .map_err(|_| Error::Internal("Cache unavailable.".into()))?;
        let row = if remove {
            values.remove(key)
        } else {
            values.get(key).cloned()
        };
        Ok(row
            .filter(|(until, _)| *until > now())
            .map(|(_, value)| value))
    }
}

#[cfg(not(feature = "database"))]
impl Context {
    pub(super) fn state(&self) -> Option<&State> {
        Some(&self.state)
    }
    pub(crate) fn worker(state: State) -> Self {
        Self {
            #[cfg(feature = "portable-auth")]
            session: Default::default(),
            params: Params::new(),
            query: Query::default(),
            state,
            mailer: mail::Mailer::Off,
            token: String::new(),
            changed: false,
            notice: String::new(),
            redirect: None,
        }
    }

    pub(crate) fn owner(&self) -> Option<String> {
        (!self.token.is_empty()).then(|| digest(&self.token))
    }

    pub fn success(&mut self, message: impl Into<String>) {
        self.notice = message.into();
    }
    pub(super) fn save_notice(&self, path: &str) -> Result<()> {
        if self.notice.len() > 16384 {
            return Err(invalid("Notice too large."));
        }
        self.state.put(&self.notice_key(path), &self.notice, 300)
    }
    pub(super) fn take_notice(&self, path: &str) -> Result<String> {
        if self.changed {
            return Ok(String::new());
        }
        Ok(self
            .state
            .read(&self.notice_key(path), true)?
            .unwrap_or_default())
    }
    fn notice_key(&self, path: &str) -> String {
        format!("notice:{}", digest(&format!("{}:{path}", self.token)))
    }
    pub(super) fn csrf(&self) -> String {
        digest(&format!("csrf:{}", self.token))
    }
    pub(super) fn can_upload(&self) -> Result<bool> {
        Ok(false)
    }
    pub(super) fn can_redirect(&self) -> bool {
        true
    }
    pub(super) fn reset_page(&self) -> bool {
        false
    }
}

#[cfg(not(feature = "database"))]
fn cookie(secure: bool) -> &'static str {
    if secure {
        "__Host-zidren-http"
    } else {
        "zidren_http"
    }
}

#[cfg(not(feature = "database"))]
impl App {
    pub(super) fn context(
        &self,
        params: Params,
        uri: &Uri,
        headers: &HeaderMap,
        write: bool,
    ) -> Result<Context> {
        let mut cookies = headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|h| h.to_str().ok())
            .flat_map(|h| h.split(';'))
            .filter_map(|s| s.trim().split_once('='))
            .filter(|(k, _)| *k == cookie(self.secure));
        let token = cookies
            .next()
            .map(|(_, v)| v)
            .filter(|v| v.len() == 64 && v.bytes().all(|c| c.is_ascii_hexdigit()));
        if cookies.next().is_some()
            || (write && (token.is_none() || !same_origin(headers, self.secure)))
        {
            return Err(Error::Forbidden);
        }
        let mut ctx = Context::worker(self.state.clone());
        #[cfg(feature = "portable-auth")]
        {
            ctx.session = crate::request_auth::RequestAuth::new(
                headers
                    .get(header::COOKIE)
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or(""),
                self.secure,
            );
        }
        ctx.mailer = self.mailer.clone();
        ctx.changed = token.is_none();
        ctx.token = token.map(str::to_owned).unwrap_or_else(random_token);
        ctx.params = params;
        ctx.query = Query::parse(uri.query().unwrap_or_default());
        Ok(ctx)
    }
}

#[cfg(not(feature = "database"))]
pub(super) fn finish(mut response: Response, ctx: &Context, secure: bool) -> Response {
    let headers = response.headers_mut();
    headers.insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    headers.insert(header::X_FRAME_OPTIONS, "DENY".parse().unwrap());
    if ctx.changed {
        let name = cookie(secure);
        let suffix = if secure { "; Secure" } else { "" };
        headers.insert(
            header::SET_COOKIE,
            format!(
                "{name}={}; Path=/; Max-Age=3600; HttpOnly; SameSite=Lax{suffix}",
                ctx.token
            )
            .parse()
            .unwrap(),
        );
    }
    #[cfg(feature = "portable-auth")]
    if let Some(value) = ctx.session.output.get() {
        headers.append(header::SET_COOKIE, value.parse().unwrap());
    }
    response
}

#[cfg(not(feature = "database"))]
pub async fn serve_http(
    site: LiveSite,
    addr: &str,
    dev: bool,
    state: State,
    routes: Routes,
    apis: ApiRoutes,
    middleware: Option<Middleware>,
) -> std::io::Result<()> {
    let secure = std::env::var("ZIDREN_HTTPS").is_ok_and(|s| s == "1");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    if !secure && !listener.local_addr()?.ip().is_loopback() {
        return Err(std::io::Error::other(
            "Bind to loopback or configure HTTPS and set ZIDREN_HTTPS=1",
        ));
    }
    let app = Arc::new(App {
        mailer: mail::Mailer::configure(dev, listener.local_addr()?.ip().is_loopback())?,
        site,
        secure,
        state,
        routes,
        apis,
        middleware,
        limits: middleware::Limits::default(),
    });
    listen(app, listener, dev).await
}
