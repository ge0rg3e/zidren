//! Request-scoped Rust API and opt-in JSON endpoints for first-party clients.
use super::*;

#[derive(Debug, serde::Serialize)]
pub struct Session {
    pub user: User,
    pub email_verified: bool,
    pub guest: bool,
    pub has_password: bool,
    pub two_factor_enabled: bool,
}

pub struct Auth<'a>(pub(super) &'a Context);
pub struct AuthMut<'a>(pub(super) &'a mut Context);

impl Context {
    pub fn auth(&self) -> Auth<'_> {
        Auth(self)
    }

    pub fn auth_mut(&mut self) -> AuthMut<'_> {
        AuthMut(self)
    }
}

impl<'a> Auth<'a> {
    pub fn list_passkeys(&self) -> Result<Vec<PasskeyInfo>> {
        passkeys::list(self.0)
    }

    pub fn two_factor_setup(&self) -> Result<Option<TwoFactorSetup>> {
        two_factor::setup(self.0)
    }

    pub fn list_sessions(&self) -> Result<Vec<ActiveSession>> {
        sessions::list(self.0)
    }

    pub fn get_session(&self) -> Result<Option<Session>> {
        let Some(user) = &self.0.user else {
            return Ok(None);
        };
        self.0
            .identity()
            .query_row(
                "SELECT password_hash<>'',
                EXISTS(SELECT 1 FROM zidren_verified WHERE user_id=?1 AND email=?2),
                EXISTS(SELECT 1 FROM zidren_guests WHERE id=?1),
                EXISTS(SELECT 1 FROM zidren_totp WHERE user_id=?1)
             FROM zidren_users WHERE id=?1 AND email=?2",
                rusqlite::params![user.id, user.email],
                |row| {
                    Ok(Session {
                        user: user.clone(),
                        has_password: row.get(0)?,
                        email_verified: row.get(1)?,
                        guest: row.get(2)?,
                        two_factor_enabled: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(Error::from)
    }

    pub fn providers(&self) -> &'a [AuthProvider] {
        self.0.auth_providers()
    }
}

impl AuthMut<'_> {
    pub fn sign_in_email_with_code(
        &mut self,
        email: &str,
        password: &str,
        code: &str,
    ) -> Result<()> {
        self.require_anonymous()?;
        self.0.login_with_code(email, password, code)
    }

    pub fn begin_two_factor(&mut self, password: &str) -> Result<()> {
        two_factor::begin(self.0, password)
    }

    pub fn confirm_two_factor(&mut self, code: &str) -> Result<Vec<String>> {
        two_factor::change(self.0, two_factor::Change::Confirm, code)
    }

    pub fn regenerate_recovery_codes(&mut self, password: &str, code: &str) -> Result<Vec<String>> {
        two_factor::change(self.0, two_factor::Change::Regenerate(password), code)
    }

    pub fn disable_two_factor(&mut self, password: &str, code: &str) -> Result<()> {
        two_factor::change(self.0, two_factor::Change::Disable(password), code).map(|_| ())
    }

    /// Revoke one other active session belonging to this account.
    pub fn revoke_session(&mut self, id: &str) -> Result<()> {
        sessions::revoke(self.0, Some(id)).map(|_| ())
    }

    /// Keep the caller signed in and return the number of sessions revoked.
    pub fn revoke_other_sessions(&mut self) -> Result<usize> {
        sessions::revoke(self.0, None)
    }

    pub fn sign_in_email(&mut self, email: &str, password: &str) -> Result<()> {
        self.require_anonymous()?;
        self.0.login(email, password)
    }

    pub fn sign_up_email(&mut self, email: &str, password: &str) -> Result<()> {
        self.require_anonymous()?;
        self.0.register(email, password)
    }

    pub fn sign_out(&mut self) -> Result<()> {
        self.0.logout()
    }

    pub fn request_verification(&mut self) -> Result<()> {
        self.0.request_verification()
    }

    pub fn verify_email(&mut self, code: &str) -> Result<()> {
        self.0.verify_email(code)
    }

    pub fn request_password_reset(&mut self, email: &str) -> Result<()> {
        self.require_anonymous()?;
        self.0.request_password_reset(email)
    }

    pub fn reset_password(&mut self, code: &str, password: &str) -> Result<()> {
        self.0.reset_password(code, password)
    }

    pub fn change_password(&mut self, current_password: &str, new_password: &str) -> Result<()> {
        self.0.change_password(current_password, new_password)
    }

    fn require_anonymous(&self) -> Result<()> {
        if self.0.user.is_some() {
            return Err(Error::Forbidden);
        }
        Ok(())
    }
}

#[derive(Default)]
pub(super) struct Endpoints {
    enabled: bool,
    email: bool,
    register: bool,
}

pub(super) enum Endpoint {
    Session,
    Providers,
    SignIn,
    SignUp,
    SignOut,
}

impl Endpoints {
    pub fn configure() -> std::io::Result<Self> {
        let settings = std::env::var("ZIDREN_AUTH_API").unwrap_or_default();
        let mut endpoints = Self::default();
        if settings.trim().is_empty() {
            return Ok(endpoints);
        }
        endpoints.enabled = true;
        for capability in settings.split(',').map(str::trim) {
            match capability {
                "session" => {}
                "email" => endpoints.email = true,
                "register" => endpoints.register = true,
                _ => {
                    return Err(std::io::Error::other(
                        "Expected session, email or register in ZIDREN_AUTH_API.",
                    ));
                }
            }
        }
        if endpoints.register && !endpoints.email {
            return Err(std::io::Error::other(
                "ZIDREN_AUTH_API requires email to enable register.",
            ));
        }
        Ok(endpoints)
    }

    pub fn endpoint(&self, path: &str) -> Option<Endpoint> {
        if !self.enabled {
            return None;
        }
        match path {
            "session" => Some(Endpoint::Session),
            "providers" => Some(Endpoint::Providers),
            "sign-in/email" if self.email => Some(Endpoint::SignIn),
            "sign-up/email" if self.register => Some(Endpoint::SignUp),
            "sign-out" => Some(Endpoint::SignOut),
            _ => None,
        }
    }
}

#[derive(serde::Deserialize)]
struct Credentials {
    email: String,
    password: String,
    #[serde(default)]
    code: String,
}

#[derive(serde::Deserialize)]
struct FactorChange {
    current_password: String,
    #[serde(default)]
    code: String,
}

#[derive(serde::Deserialize)]
struct Address {
    email: String,
}

#[derive(serde::Deserialize)]
struct Verification {
    code: String,
}

#[derive(serde::Deserialize)]
struct SessionTarget {
    id: String,
}

#[derive(serde::Deserialize)]
struct PasswordReset {
    code: String,
    password: String,
    confirmation: Option<String>,
}

#[derive(serde::Deserialize)]
struct PasswordChange {
    current_password: String,
    new_password: String,
    confirmation: Option<String>,
}

pub(super) fn submit(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    match name {
        "auth.sign_in_email" | "auth.sign_up_email" => {
            let input: Credentials = form.parse()?;
            if name == "auth.sign_in_email" {
                ctx.auth_mut()
                    .sign_in_email_with_code(&input.email, &input.password, &input.code)
            } else {
                ctx.auth_mut().sign_up_email(&input.email, &input.password)
            }
        }
        "auth.sign_out" => ctx.auth_mut().sign_out(),
        "auth.remove_passkey" => {
            let input: passkeys::Removal = form.parse()?;
            ctx.auth_mut()
                .remove_passkey(&input.id, &input.current_password, &input.code)?;
            ctx.success("Passkey removed.");
            Ok(())
        }
        "auth.begin_two_factor" => {
            let input: FactorChange = form.parse()?;
            ctx.auth_mut().begin_two_factor(&input.current_password)
        }
        "auth.confirm_two_factor" => {
            ctx.recovery_codes = ctx
                .auth_mut()
                .confirm_two_factor(&form.parse::<Verification>()?.code)?;
            Ok(())
        }
        "auth.regenerate_recovery_codes" => {
            let input: FactorChange = form.parse()?;
            ctx.recovery_codes = ctx
                .auth_mut()
                .regenerate_recovery_codes(&input.current_password, &input.code)?;
            Ok(())
        }
        "auth.disable_two_factor" => {
            let input: FactorChange = form.parse()?;
            ctx.auth_mut()
                .disable_two_factor(&input.current_password, &input.code)?;
            ctx.success("Two-factor authentication disabled.");
            Ok(())
        }
        "auth.revoke_session" => {
            let target: SessionTarget = form.parse()?;
            ctx.auth_mut().revoke_session(&target.id)?;
            ctx.success("Session revoked.");
            Ok(())
        }
        "auth.revoke_other_sessions" => {
            ctx.auth_mut().revoke_other_sessions()?;
            ctx.success("Signed out of all other sessions.");
            Ok(())
        }
        "auth.request_verification" => {
            ctx.auth_mut().request_verification()?;
            ctx.success("Check your inbox for a verification code.");
            Ok(())
        }
        "auth.verify_email" => {
            ctx.auth_mut()
                .verify_email(&form.parse::<Verification>()?.code)?;
            ctx.success("Email verified.");
            Ok(())
        }
        "auth.request_password_reset" => {
            ctx.auth_mut()
                .request_password_reset(&form.parse::<Address>()?.email)?;
            ctx.success("If the account exists, a reset code is on its way.");
            Ok(())
        }
        "auth.change_password" => {
            ctx.require_user()?;
            let input: PasswordChange = form.parse()?;
            if input
                .confirmation
                .is_some_and(|value| value != input.new_password)
            {
                return Err(invalid("Passwords do not match."));
            }
            ctx.auth_mut()
                .change_password(&input.current_password, &input.new_password)?;
            ctx.success("Password changed. Your other sessions have been signed out.");
            Ok(())
        }
        "auth.reset_password" => {
            let input: PasswordReset = form.parse()?;
            if input
                .confirmation
                .is_some_and(|value| value != input.password)
            {
                return Err(invalid("Passwords do not match."));
            }
            ctx.auth_mut()
                .reset_password(&input.code, &input.password)?;
            ctx.success("Password updated. Sign in with your new password.");
            Ok(())
        }
        _ => organizations::submit(ctx, name, form),
    }
}

pub(super) fn same_origin(headers: &HeaderMap, secure: bool) -> bool {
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

impl Endpoint {
    pub fn respond(
        &self,
        method: &Method,
        headers: &HeaderMap,
        body: &[u8],
        secure: bool,
        start: impl FnOnce(bool) -> Result<Context>,
    ) -> Response {
        let write = !matches!(self, Self::Session | Self::Providers);
        if !same_origin(headers, secure) {
            return api::error(StatusCode::FORBIDDEN, "Forbidden.");
        }
        if method != if write { Method::POST } else { Method::GET } {
            return api::error(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
        }
        if write
            && !headers
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|s| {
                    s.split(';')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .eq_ignore_ascii_case("application/json")
                })
        {
            return api::error(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Expected application/json.",
            );
        }
        let run = || {
            let mut ctx = start(write)?;
            if write
                && !headers
                    .get("x-zidren-csrf")
                    .is_some_and(|v| v == ctx.csrf().as_str())
            {
                return Err(Error::Forbidden);
            }
            match self {
                Self::SignIn | Self::SignUp => {
                    let credentials: Credentials =
                        serde_json::from_slice(body).map_err(|_| Error::BadJson)?;
                    let mut auth = ctx.auth_mut();
                    if matches!(self, Self::SignIn) {
                        auth.sign_in_email_with_code(
                            &credentials.email,
                            &credentials.password,
                            &credentials.code,
                        )?;
                    } else {
                        auth.sign_up_email(&credentials.email, &credentials.password)?;
                    }
                }
                Self::SignOut => ctx.auth_mut().sign_out()?,
                _ => {}
            }
            let data = if matches!(self, Self::Providers) {
                json!(ctx.auth().providers())
            } else {
                json!(ctx.auth().get_session()?)
            };
            let mut response = api::json_response(StatusCode::OK, data);
            response
                .headers_mut()
                .insert("x-zidren-csrf", ctx.csrf().parse().unwrap());
            Ok(finish(response, &ctx, secure))
        };
        match run() {
            Ok(response) => response,
            Err(Error::BadJson) => {
                api::error(StatusCode::BAD_REQUEST, "Expected email and password.")
            }
            Err(Error::Invalid(message)) => api::error(StatusCode::UNPROCESSABLE_ENTITY, &message),
            Err(Error::Forbidden) => api::error(StatusCode::FORBIDDEN, "Forbidden."),
            Err(_) => api::error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Authentication unavailable.",
            ),
        }
    }
}
