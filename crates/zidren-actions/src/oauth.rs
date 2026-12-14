//! Server-side authorization code flow. Only AuthProvider is exposed to page loaders.
use super::*;
use auth::{normalize, random_token};
use axum::response::Redirect;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use reqwest::{Client, RequestBuilder};
use rusqlite::params;
use std::{io, time::Duration};
use url::Url;

#[cfg(test)]
mod tests;

#[derive(serde::Serialize)]
pub struct AuthProvider {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Default)]
pub(super) struct Providers {
    pub public: Arc<[AuthProvider]>,
    enabled: BTreeMap<String, Provider>,
}

struct Provider {
    client: Client,
    client_id: String,
    secret: String,
    callback: String,
    namespace: String,
    endpoints: Endpoints,
}

struct Endpoints {
    name: String,
    authorize: Url,
    token: Url,
    profile: Url,
    scope: &'static str,
    basic: bool,
    kind: Profile,
}

enum Profile {
    Standard,
    GitHub(Url),
    Discord,
    Dropbox,
    Slack,
}

fn preset(id: &str) -> Option<Endpoints> {
    let common = "openid profile email";
    let (name, authorize, token, profile, scope, kind) = match id {
        "google" => (
            "Google",
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
            "https://openidconnect.googleapis.com/v1/userinfo",
            common,
            Profile::Standard,
        ),
        "github" => (
            "GitHub",
            "https://github.com/login/oauth/authorize",
            "https://github.com/login/oauth/access_token",
            "https://api.github.com/user",
            "read:user user:email",
            Profile::GitHub(Url::parse("https://api.github.com/user/emails").unwrap()),
        ),
        "discord" => (
            "Discord",
            "https://discord.com/oauth2/authorize",
            "https://discord.com/api/oauth2/token",
            "https://discord.com/api/v10/users/@me",
            "identify email",
            Profile::Discord,
        ),
        "dropbox" => (
            "Dropbox",
            "https://www.dropbox.com/oauth2/authorize",
            "https://api.dropboxapi.com/oauth2/token",
            "https://api.dropboxapi.com/2/users/get_current_account",
            "account_info.read",
            Profile::Dropbox,
        ),
        "gitlab" => (
            "GitLab",
            "https://gitlab.com/oauth/authorize",
            "https://gitlab.com/oauth/token",
            "https://gitlab.com/oauth/userinfo",
            common,
            Profile::Standard,
        ),
        "linkedin" => (
            "LinkedIn",
            "https://www.linkedin.com/oauth/v2/authorization",
            "https://www.linkedin.com/oauth/v2/accessToken",
            "https://api.linkedin.com/v2/userinfo",
            common,
            Profile::Standard,
        ),
        "slack" => (
            "Slack",
            "https://slack.com/openid/connect/authorize",
            "https://slack.com/api/openid.connect.token",
            "https://slack.com/api/openid.connect.userInfo",
            common,
            Profile::Slack,
        ),
        _ => return None,
    };
    Some(Endpoints {
        name: name.into(),
        authorize: Url::parse(authorize).unwrap(),
        token: Url::parse(token).unwrap(),
        profile: Url::parse(profile).unwrap(),
        scope,
        basic: false,
        kind,
    })
}

fn required(get: &impl Fn(&str) -> Option<String>, key: &str) -> io::Result<String> {
    get(key)
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| io::Error::other(format!("Set {key} for social sign-in.")))
}

fn server_url(raw: &str, secure: bool) -> io::Result<Url> {
    let bad =
        || io::Error::other("Invalid auth URL. Use HTTPS or HTTP on loopback for development.");
    let url = Url::parse(raw).map_err(|_| bad())?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.fragment().is_some()
        || url.query().is_some()
        || url.host().is_none()
        || if secure {
            url.scheme() != "https"
        } else {
            url.scheme() != "http"
                || !matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
        }
    {
        return Err(bad());
    }
    Ok(url)
}

impl Providers {
    pub async fn configure(secure: bool) -> io::Result<Self> {
        Self::load(secure, |key| std::env::var(key).ok()).await
    }

    async fn load(secure: bool, get: impl Fn(&str) -> Option<String>) -> io::Result<Self> {
        let selection = get("ZIDREN_AUTH_PROVIDERS").unwrap_or_default();
        if selection.trim().is_empty() {
            return Ok(Self::default());
        }
        let base = server_url(&required(&get, "ZIDREN_AUTH_URL")?, secure)?;
        if base.path() != "/" {
            return Err(io::Error::other(
                "ZIDREN_AUTH_URL must be an origin without a path.",
            ));
        }
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(10))
            .https_only(true)
            .user_agent("Zidren")
            .build()
            .map_err(|_| io::Error::other("Cannot initialize the auth HTTP client."))?;
        let mut public = Vec::new();
        let mut enabled = BTreeMap::new();
        for entry in selection.split(',').map(str::trim) {
            let custom = entry.strip_prefix("oidc:");
            let id = custom.unwrap_or(entry);
            if id.is_empty()
                || matches!(id, "session" | "providers" | "sign_out")
                || id.len() > 40
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
                || enabled.contains_key(id)
                || custom.is_some() && preset(id).is_some()
            {
                return Err(io::Error::other(
                    "Invalid or duplicate ZIDREN_AUTH_PROVIDERS entry.",
                ));
            }
            let prefix = format!("ZIDREN_{}", id.to_ascii_uppercase());
            let (namespace, endpoints) = if custom.is_some() {
                let issuer = required(&get, &format!("{prefix}_ISSUER"))?;
                let name = get(&format!("{prefix}_NAME")).unwrap_or_else(|| id.into());
                let endpoints = discover(&client, &issuer, name).await?;
                (format!("{entry}:{issuer}"), endpoints)
            } else {
                (
                    id.into(),
                    preset(id)
                        .ok_or_else(|| io::Error::other(format!("Unknown auth provider {id}.")))?,
                )
            };
            let url = format!("/_zidren/auth/{id}");
            let callback = format!("{}{url}/callback", base.origin().ascii_serialization());
            public.push(AuthProvider {
                id: id.into(),
                name: endpoints.name.clone(),
                url,
            });
            enabled.insert(
                id.into(),
                Provider {
                    client: client.clone(),
                    client_id: required(&get, &format!("{prefix}_CLIENT_ID"))?,
                    secret: required(&get, &format!("{prefix}_CLIENT_SECRET"))?,
                    callback,
                    namespace,
                    endpoints,
                },
            );
        }
        Ok(Self {
            public: public.into(),
            enabled,
        })
    }

    pub fn handle(
        &self,
        route: &str,
        method: &Method,
        headers: &HeaderMap,
        secure: bool,
        start: impl FnOnce() -> Result<Context>,
    ) -> Result<Response> {
        let callback = route.strip_suffix("/callback");
        let provider = self
            .enabled
            .get(callback.unwrap_or(route))
            .ok_or(Error::NotFound)?;
        if method != Method::GET {
            return Ok(StatusCode::METHOD_NOT_ALLOWED.into_response());
        }
        if headers.contains_key("x-zidren-navigation") || headers.contains_key("x-zidren-update") {
            return Ok(StatusCode::NO_CONTENT.into_response());
        }
        let mut ctx = start()?;
        let response = if ctx.user.is_some() {
            Redirect::to("/").into_response()
        } else if callback.is_some() {
            match provider.complete(&mut ctx) {
                Ok(()) => Redirect::to("/").into_response(),
                Err(Error::Invalid(message)) => (StatusCode::BAD_REQUEST, message).into_response(),
                Err(Error::Forbidden) => {
                    (StatusCode::FORBIDDEN, "Sign-in expired. Start again.").into_response()
                }
                Err(_) => {
                    (StatusCode::BAD_GATEWAY, "Sign-in unavailable. Try again.").into_response()
                }
            }
        } else {
            if headers
                .get("sec-fetch-site")
                .is_some_and(|s| s != "same-origin" && s != "none")
            {
                return Err(Error::Forbidden);
            }
            Redirect::to(provider.begin(&ctx)?.as_str()).into_response()
        };
        let mut response = finish(response, &ctx, secure);
        response
            .headers_mut()
            .insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
        Ok(response)
    }
}

// Bound provider responses. Errors never contain a token, profile, URL or upstream body.
async fn request(request: RequestBuilder) -> Result<Data> {
    let failed = || Error::Internal("Sign-in provider request failed.".into());
    let mut response = request
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| failed())?;
    if !response.status().is_success() {
        return Err(failed());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| failed())? {
        if body.len() + chunk.len() > 256 * 1024 {
            return Err(failed());
        }
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|_| failed())
}

async fn discover(client: &Client, issuer: &str, name: String) -> io::Result<Endpoints> {
    server_url(issuer, true)?;
    let bad = || io::Error::other("Invalid or unavailable identity provider metadata.");
    let url = format!(
        "{}/.well-known/openid-configuration",
        issuer.trim_end_matches('/')
    );
    let data = request(client.get(url)).await.map_err(|_| bad())?;
    metadata(issuer, name, &data)
}

fn metadata(issuer: &str, name: String, data: &Data) -> io::Result<Endpoints> {
    let origin = server_url(issuer, true)?.origin();
    let bad = || io::Error::other("Invalid identity provider metadata.");
    if data["issuer"].as_str() != Some(issuer) {
        return Err(bad());
    }
    // A discovery document cannot send the client secret or access token to another host.
    let endpoint = |key: &str| {
        let url = server_url(data[key].as_str().ok_or_else(bad)?, true)?;
        if url.origin() != origin {
            return Err(bad());
        }
        Ok(url)
    };
    if data["code_challenge_methods_supported"]
        .as_array()
        .is_none_or(|methods| !methods.iter().any(|m| m == "S256"))
    {
        return Err(bad());
    }
    let basic = match data["token_endpoint_auth_methods_supported"].as_array() {
        Some(methods) if methods.iter().any(|m| m == "client_secret_post") => false,
        Some(methods) if !methods.iter().any(|m| m == "client_secret_basic") => return Err(bad()),
        _ => true,
    };
    Ok(Endpoints {
        name,
        authorize: endpoint("authorization_endpoint")?,
        token: endpoint("token_endpoint")?,
        profile: endpoint("userinfo_endpoint")?,
        scope: "openid profile email",
        basic,
        kind: Profile::Standard,
    })
}

impl Provider {
    fn begin(&self, ctx: &Context) -> Result<Url> {
        let state = random_token();
        let verifier = random_token();
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let mut url = self.endpoints.authorize.clone();
        url.query_pairs_mut()
            .append_pair("response_type", "code")
            .append_pair("client_id", &self.client_id)
            .append_pair("redirect_uri", &self.callback)
            .append_pair("scope", self.endpoints.scope)
            .append_pair("state", &state)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256");
        ctx.identity().execute(
            "DELETE FROM zidren_oauth_states WHERE expires<=unixepoch()",
            [],
        )?;
        ctx.identity().execute(
            "INSERT OR REPLACE INTO zidren_oauth_states(session,provider,state_hash,verifier,expires)
             VALUES(?1,?2,?3,?4,unixepoch()+600)",
            params![digest(&ctx.token),self.namespace,digest(&state),verifier])?;
        Ok(url)
    }

    fn complete(&self, ctx: &mut Context) -> Result<()> {
        let [state] = ctx.query.all("state") else {
            return Err(Error::Forbidden);
        };
        let session = digest(&ctx.token);
        // Consume once before network I/O, including when the user declines.
        let verifier: String = ctx
            .identity()
            .query_row(
                "DELETE FROM zidren_oauth_states WHERE session=?1 AND provider=?2 AND state_hash=?3
             AND expires>unixepoch() RETURNING verifier",
                params![session, self.namespace, digest(state)],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::Forbidden)?;
        let [code] = ctx.query.all("code") else {
            return Err(invalid("Sign-in cancelled."));
        };
        if code.is_empty() || ctx.query.get("error").is_some() {
            return Err(invalid("Sign-in cancelled."));
        }
        let identity =
            tokio::runtime::Handle::current().block_on(self.exchange(code, &verifier))?;
        ctx.rotate_with(|tx| {
            if !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id IS NULL AND expires>unixepoch())",
                [&session], |r| r.get::<_, bool>(0),
            )? {
                return Err(Error::Forbidden);
            }
            let user = identity.resolve(tx, &self.namespace)?;
            // A provider callback alone cannot satisfy a local second factor.
            if two_factor::enabled(tx, user.id)? {
                return Err(Error::Forbidden);
            }
            Ok(Some(user))
        })
    }

    async fn exchange(&self, code: &str, verifier: &str) -> Result<Identity> {
        let ep = &self.endpoints;
        let mut form = vec![
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", self.callback.as_str()),
            ("code_verifier", verifier),
        ];
        let mut token = self.client.post(ep.token.clone());
        if ep.basic {
            let encode =
                |v: &str| url::form_urlencoded::byte_serialize(v.as_bytes()).collect::<String>();
            token = token.basic_auth(encode(&self.client_id), Some(encode(&self.secret)));
        } else {
            form.extend([
                ("client_id", self.client_id.as_str()),
                ("client_secret", self.secret.as_str()),
            ]);
        }
        let grant = request(token.form(&form)).await?;
        let access = grant["access_token"]
            .as_str()
            .filter(|v| !v.is_empty())
            .ok_or(Error::Forbidden)?;
        // Read the profile directly from the configured provider using the server-obtained token.
        let profile = if matches!(ep.kind, Profile::Slack | Profile::Dropbox) {
            self.client.post(ep.profile.clone())
        } else {
            self.client.get(ep.profile.clone())
        };
        let data = request(profile.bearer_auth(access)).await?;
        let (subject, email) = match &ep.kind {
            Profile::GitHub(emails) => {
                let id = data["id"].as_u64().ok_or(Error::Forbidden)?;
                let addresses =
                    request(self.client.get(emails.clone()).bearer_auth(access)).await?;
                let email = addresses
                    .as_array()
                    .and_then(|list| {
                        list.iter()
                            .find(|email| email["primary"] == true && email["verified"] == true)
                    })
                    .and_then(|row| row["email"].as_str())
                    .map(str::to_owned);
                (id.to_string(), email)
            }
            kind => {
                let (id, verified) = match kind {
                    Profile::Discord => ("id", "verified"),
                    Profile::Dropbox => ("account_id", "email_verified"),
                    _ => ("sub", "email_verified"),
                };
                let subject = data[id].as_str().ok_or(Error::Forbidden)?;
                let email = data["email"]
                    .as_str()
                    .filter(|_| data[verified] == true)
                    .map(str::to_owned);
                (subject.to_owned(), email)
            }
        };
        if subject.is_empty() || subject.len() > 255 || subject.chars().any(char::is_control) {
            return Err(Error::Forbidden);
        }
        let email = normalize(
            &email.ok_or_else(|| invalid("Sign-in requires a verified email address."))?,
        )?;
        Ok(Identity { subject, email })
    }
}

struct Identity {
    subject: String,
    email: String,
}

impl Identity {
    fn resolve(&self, tx: &identity::Transaction<'_>, provider: &str) -> Result<User> {
        // Only a previously bound provider subject can reopen an existing account.
        if let Some(user) = tx
            .query_row(
                "SELECT u.id,u.email FROM zidren_identities i JOIN zidren_users u ON u.id=i.user_id
             WHERE i.provider=?1 AND i.subject=?2",
                params![provider, self.subject],
                |r| {
                    Ok(User {
                        id: r.get(0)?,
                        email: r.get(1)?,
                    })
                },
            )
            .optional()?
        {
            if user.email != self.email {
                return Err(invalid("Your provider email changed. Contact support."));
            }
            return Ok(user);
        }
        if tx.execute("INSERT INTO zidren_users(email,password_hash) VALUES(?1,'') ON CONFLICT(email) DO NOTHING",
            [&self.email])? != 1 {
            return Err(invalid("Use your original sign-in method for this account."));
        }
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO zidren_identities(provider,subject,user_id) VALUES(?1,?2,?3)",
            params![provider, self.subject, id],
        )?;
        tx.execute(
            "INSERT INTO zidren_verified(user_id,email,verified_at) VALUES(?1,?2,unixepoch())",
            params![id, self.email],
        )?;
        Ok(User {
            id,
            email: self.email.clone(),
        })
    }
}
