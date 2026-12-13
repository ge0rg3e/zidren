//! First-party Zidren authentication for native Rust and browser WebAssembly.
#[cfg(not(target_arch = "wasm32"))]
use reqwest::{Client, header::HeaderValue};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use url::Url;

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Session {
    pub user: User,
    pub email_verified: bool,
    pub guest: bool,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub email: String,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug)]
pub enum Error {
    InvalidOrigin,
    Request,
    Rejected { status: u16, message: String },
    InvalidResponse,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidOrigin => {
                f.write_str("Use the application's HTTPS origin or HTTP on loopback.")
            }
            Self::Request => f.write_str("Auth request failed."),
            Self::Rejected { status, message } => write!(f, "{status}: {message}"),
            Self::InvalidResponse => f.write_str("Invalid Zidren authentication response."),
        }
    }
}
impl std::error::Error for Error {}

type Result<T> = std::result::Result<T, Error>;

/// Keep one client per user. Browser builds share the current origin's HTTP-only cookie.
pub struct AuthClient {
    #[cfg(not(target_arch = "wasm32"))]
    http: Client,
    origin: String,
    csrf: Option<String>,
}

impl AuthClient {
    pub fn new(origin: &str) -> Result<Self> {
        let url = Url::parse(origin).map_err(|_| Error::InvalidOrigin)?;
        if !url.username().is_empty()
            || url.password().is_some()
            || url.host().is_none()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || !(url.scheme() == "https"
                || url.scheme() == "http"
                    && matches!(url.host_str(), Some("127.0.0.1" | "localhost" | "[::1]")))
        {
            return Err(Error::InvalidOrigin);
        }
        let origin = url.origin().ascii_serialization();
        #[cfg(target_arch = "wasm32")]
        if origin
            != Self::location()?
                .origin()
                .map_err(|_| Error::InvalidOrigin)?
        {
            return Err(Error::InvalidOrigin);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let http = Client::builder()
            .cookie_store(true)
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|_| Error::Request)?;
        Ok(Self {
            #[cfg(not(target_arch = "wasm32"))]
            http,
            origin,
            csrf: None,
        })
    }

    #[cfg(target_arch = "wasm32")]
    fn location() -> Result<web_sys::Location> {
        Ok(web_sys::window().ok_or(Error::InvalidOrigin)?.location())
    }

    #[cfg(target_arch = "wasm32")]
    pub fn browser() -> Result<Self> {
        Self::new(
            &Self::location()?
                .origin()
                .map_err(|_| Error::InvalidOrigin)?,
        )
    }

    /// Start a full browser navigation. The server handles the callback and sets the session.
    #[cfg(target_arch = "wasm32")]
    pub async fn sign_in_social(&mut self, provider: &str) -> Result<()> {
        let url = self.social_url(provider).await?;
        Self::location()?
            .assign(&url)
            .map_err(|_| Error::InvalidOrigin)
    }

    /// Open this URL in the browser that should receive the social session.
    pub async fn social_url(&mut self, provider: &str) -> Result<String> {
        let path = format!("/_zidren/auth/{provider}");
        if !self
            .providers()
            .await?
            .iter()
            .any(|entry| entry.id == provider && entry.url == path)
        {
            return Err(Error::Rejected {
                status: 404,
                message: "Provider unavailable.".into(),
            });
        }
        Ok(format!("{}{path}", self.origin))
    }

    pub async fn providers(&mut self) -> Result<Vec<Provider>> {
        self.send("providers", None).await
    }

    pub async fn get_session(&mut self) -> Result<Option<Session>> {
        self.send("session", None).await
    }

    pub async fn sign_in_email(&mut self, email: &str, password: &str) -> Result<Session> {
        self.email("sign-in/email", email, password).await
    }

    pub async fn sign_up_email(&mut self, email: &str, password: &str) -> Result<Session> {
        self.email("sign-up/email", email, password).await
    }

    pub async fn sign_out(&mut self) -> Result<()> {
        self.ensure_csrf().await?;
        self.send("sign-out", Some(json!({}))).await
    }

    async fn email(&mut self, path: &str, email: &str, password: &str) -> Result<Session> {
        self.ensure_csrf().await?;
        self.send(path, Some(json!({"email":email,"password":password})))
            .await
    }

    async fn ensure_csrf(&mut self) -> Result<()> {
        if self.csrf.is_none() {
            self.get_session().await?;
        }
        Ok(())
    }

    async fn send<T: DeserializeOwned>(&mut self, path: &str, data: Option<Value>) -> Result<T> {
        let url = format!("{}/_zidren/auth/{path}", self.origin);
        let (status, token, body) = self.request(&url, data).await?;
        if !(200..300).contains(&status) {
            let message = serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|v| v["error"].as_str().map(String::from))
                .unwrap_or_else(|| "Authentication failed.".into());
            return Err(Error::Rejected { status, message });
        }
        self.csrf = Some(
            token
                .filter(|t| t.len() == 64 && t.bytes().all(|c| c.is_ascii_hexdigit()))
                .ok_or(Error::InvalidResponse)?,
        );
        serde_json::from_slice(&body).map_err(|_| Error::InvalidResponse)
    }

    #[cfg(not(target_arch = "wasm32"))]
    async fn request(
        &mut self,
        url: &str,
        data: Option<Value>,
    ) -> Result<(u16, Option<String>, Vec<u8>)> {
        let request = match data {
            Some(data) => {
                let mut csrf =
                    HeaderValue::from_str(&self.csrf.take().ok_or(Error::InvalidResponse)?)
                        .map_err(|_| Error::InvalidResponse)?;
                csrf.set_sensitive(true);
                self.http
                    .post(url)
                    .header("x-zidren-csrf", csrf)
                    .json(&data)
            }
            None => self.http.get(url),
        };
        let response = request.send().await.map_err(|_| Error::Request)?;
        let status = response.status().as_u16();
        let token = response
            .headers()
            .get("x-zidren-csrf")
            .and_then(|v| v.to_str().ok())
            .map(String::from);
        let body = response.bytes().await.map_err(|_| Error::Request)?;
        Ok((status, token, body.to_vec()))
    }

    #[cfg(target_arch = "wasm32")]
    async fn request(
        &mut self,
        url: &str,
        data: Option<Value>,
    ) -> Result<(u16, Option<String>, Vec<u8>)> {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        use web_sys::{
            Headers, RequestCache, RequestCredentials, RequestInit, RequestMode, RequestRedirect,
            Response,
        };
        let failed = |_| Error::Request;
        let init = RequestInit::new();
        init.set_mode(RequestMode::SameOrigin);
        init.set_credentials(RequestCredentials::SameOrigin);
        init.set_redirect(RequestRedirect::Error);
        init.set_cache(RequestCache::NoStore);
        if let Some(data) = data {
            let headers = Headers::new().map_err(failed)?;
            headers
                .set("Content-Type", "application/json")
                .map_err(failed)?;
            headers
                .set(
                    "x-zidren-csrf",
                    &self.csrf.take().ok_or(Error::InvalidResponse)?,
                )
                .map_err(failed)?;
            init.set_headers(&headers);
            init.set_method("POST");
            init.set_body(&data.to_string().into());
        }
        let window = web_sys::window().ok_or(Error::InvalidOrigin)?;
        let response: Response = JsFuture::from(window.fetch_with_str_and_init(url, &init))
            .await
            .map_err(failed)?
            .dyn_into()
            .map_err(failed)?;
        let token = response.headers().get("x-zidren-csrf").map_err(failed)?;
        let body = JsFuture::from(response.text().map_err(failed)?)
            .await
            .map_err(failed)?
            .as_string()
            .ok_or(Error::InvalidResponse)?;
        Ok((response.status(), token, body.into_bytes()))
    }
}
