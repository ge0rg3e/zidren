use super::*;
use serde::de::DeserializeOwned;

pub type ApiRoutes = BTreeMap<String, Api>;
type Handler = Box<dyn Fn(&Context, &[u8]) -> Result<String> + Send + Sync>;
#[cfg(feature = "database")]
type StripeWebhook = fn(&Context, StripeEvent) -> Result<Data>;

fn encode(value: impl serde::Serialize) -> Result<String> {
    serde_json::to_string(&value).map_err(|e| Error::Internal(e.to_string()))
}

/// One file's JSON handlers, registered by the application generator.
#[derive(Default)]
pub struct Api {
    #[cfg(feature = "websocket")]
    pub(super) socket: Option<fn(&Context) -> Result<Socket>>,
    pub(super) streaming: Option<fn(&Context) -> Result<Stream>>,
    methods: BTreeMap<&'static str, Handler>,
    #[cfg(feature = "database")]
    webhook: Option<StripeWebhook>,
}
impl Api {
    #[cfg(feature = "websocket")]
    pub fn websocket(mut self, handler: fn(&Context) -> Result<Socket>) -> Self {
        self.socket = Some(handler);
        self
    }

    pub fn stream(mut self, handler: fn(&Context) -> Result<Stream>) -> Self {
        self.streaming = Some(handler);
        self
    }

    #[cfg(feature = "database")]
    pub fn stripe_webhook(mut self, handler: StripeWebhook) -> Self {
        self.webhook = Some(handler);
        self
    }

    #[cfg(feature = "database")]
    pub(super) fn is_webhook(&self, method: &Method) -> bool {
        method == Method::POST && self.webhook.is_some()
    }

    pub fn get<R: serde::Serialize + 'static>(
        mut self,
        handler: fn(&Context) -> Result<R>,
    ) -> Self {
        self.methods
            .insert("GET", Box::new(move |ctx, _| encode(handler(ctx)?)));
        self
    }

    pub fn delete(mut self, handler: Load) -> Self {
        self.methods
            .insert("DELETE", Box::new(move |ctx, _| encode(handler(ctx)?)));
        self
    }

    pub fn post<T: DeserializeOwned + 'static>(
        self,
        handler: fn(&Context, T) -> Result<Data>,
    ) -> Self {
        self.write("POST", handler)
    }

    pub fn function<T: DeserializeOwned + 'static, R: serde::Serialize + 'static>(
        self,
        handler: fn(&Context, T) -> Result<R>,
    ) -> Self {
        self.write("POST", handler)
    }

    pub fn put<T: DeserializeOwned + 'static>(
        self,
        handler: fn(&Context, T) -> Result<Data>,
    ) -> Self {
        self.write("PUT", handler)
    }

    pub fn patch<T: DeserializeOwned + 'static>(
        self,
        handler: fn(&Context, T) -> Result<Data>,
    ) -> Self {
        self.write("PATCH", handler)
    }

    fn write<T: DeserializeOwned + 'static, R: serde::Serialize + 'static>(
        mut self,
        method: &'static str,
        handler: fn(&Context, T) -> Result<R>,
    ) -> Self {
        self.methods.insert(
            method,
            Box::new(move |ctx, bytes| {
                let input = serde_json::from_slice(bytes).map_err(|error| {
                    if error.is_data() {
                        invalid("Check the submitted fields.")
                    } else {
                        Error::BadJson
                    }
                })?;
                encode(handler(ctx, input)?)
            }),
        );
        self
    }

    pub(super) fn respond(
        &self,
        method: &Method,
        headers: &HeaderMap,
        body: &[u8],
        secure: bool,
        start: impl FnOnce(bool) -> Result<Context>,
    ) -> Response {
        let verb = if method == Method::HEAD {
            "GET"
        } else {
            method.as_str()
        };
        #[cfg(feature = "database")]
        if verb == "POST"
            && let Some(handler) = self.webhook
        {
            return Self::respond_webhook(handler, headers, body, start);
        }
        let Some(handler) = self.methods.get(verb) else {
            let mut response = error(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
            let mut allowed: Vec<_> = self.methods.keys().copied().collect();
            #[cfg(feature = "database")]
            if self.webhook.is_some() {
                allowed.push("POST");
            }
            #[cfg(feature = "websocket")]
            if self.socket.is_some() {
                allowed.push("GET");
            }
            if self.streaming.is_some() {
                allowed.push("GET");
            }
            if self.methods.contains_key("GET") {
                allowed.push("HEAD");
            }
            response
                .headers_mut()
                .insert(header::ALLOW, allowed.join(", ").parse().unwrap());
            return response;
        };
        if matches!(verb, "POST" | "PUT" | "PATCH")
            && !headers
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .is_some_and(|v| {
                    v.split(';')
                        .next()
                        .unwrap()
                        .trim()
                        .eq_ignore_ascii_case("application/json")
                })
        {
            return error(
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "Expected application/json.",
            );
        }
        let run = || {
            let ctx = if verb == "GET" {
                start(false)?
            } else {
                let csrf = headers.get("x-zidren-csrf").ok_or(Error::Forbidden)?;
                // Reject mismatches before opening storage. The actual session
                // still has to exist and pass the normal expiry and origin checks.
                #[cfg(feature = "database")]
                {
                    let token = session_cookie(headers, secure).ok_or(Error::Forbidden)?;
                    if csrf != auth::csrf_for(token).as_str() {
                        return Err(Error::Forbidden);
                    }
                }
                let ctx = start(true)?;
                if csrf != ctx.csrf().as_str() {
                    return Err(Error::Forbidden);
                }
                ctx
            };
            let data = handler(&ctx, body)?;
            Ok((ctx, data))
        };
        match run() {
            Ok((ctx, data)) => {
                let status = if verb == "POST" {
                    StatusCode::CREATED
                } else {
                    StatusCode::OK
                };
                let mut response = encoded_response(status, data);
                if verb == "GET" {
                    response
                        .headers_mut()
                        .insert("x-zidren-csrf", ctx.csrf().parse().unwrap());
                }
                super::finish(response, &ctx, secure)
            }
            Err(Error::BadJson) => error(StatusCode::BAD_REQUEST, "Invalid JSON."),
            Err(Error::RateLimited) => error(StatusCode::TOO_MANY_REQUESTS, "Too many requests."),
            Err(Error::Fields(errors)) => {
                json_response(StatusCode::UNPROCESSABLE_ENTITY, json!({"errors":errors}))
            }
            Err(Error::Invalid(message)) => error(StatusCode::UNPROCESSABLE_ENTITY, &message),
            Err(Error::Forbidden) => error(StatusCode::FORBIDDEN, "Forbidden."),
            Err(Error::NotFound) => error(StatusCode::NOT_FOUND, "Not found."),
            Err(Error::Internal(message)) => {
                eprintln!("API error: {message}");
                error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error.")
            }
        }
    }

    #[cfg(feature = "database")]
    fn respond_webhook(
        handler: StripeWebhook,
        headers: &HeaderMap,
        body: &[u8],
        start: impl FnOnce(bool) -> Result<Context>,
    ) -> Response {
        let run = || {
            let signature = headers
                .get("stripe-signature")
                .and_then(|value| value.to_str().ok())
                .ok_or_else(|| invalid("Missing Stripe signature."))?;
            let event = Stripe::verify_webhook(body, signature)?;
            let ctx = start(false)?;
            let result = event.dispatch(&ctx, handler)?;
            Ok(json_response(StatusCode::OK, result))
        };
        match run() {
            Ok(response) => response,
            Err(Error::Invalid(_)) => error(StatusCode::BAD_REQUEST, "Invalid Stripe webhook."),
            Err(Error::Forbidden) => error(StatusCode::FORBIDDEN, "Forbidden."),
            Err(Error::RateLimited) => error(StatusCode::TOO_MANY_REQUESTS, "Too many requests."),
            Err(_) => error(StatusCode::INTERNAL_SERVER_ERROR, "Webhook unavailable."),
        }
    }
}

pub(super) fn error(status: StatusCode, message: &str) -> Response {
    json_response(status, json!({"error":message}))
}

pub(super) fn json_response(status: StatusCode, data: Data) -> Response {
    encoded_response(status, data.to_string())
}

fn encoded_response(status: StatusCode, data: String) -> Response {
    (
        status,
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::CACHE_CONTROL, "private, no-store"),
            (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        ],
        data,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_csrf_never_opens_storage() {
        let api = Api::default().delete(|_| unreachable!());
        let res = api.respond(&Method::DELETE, &HeaderMap::new(), &[], true, |_| {
            panic!("unexpected context")
        });
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    #[cfg(feature = "database")]
    #[test]
    fn csrf_precheck_does_not_authorize_an_expired_session() {
        let api = Api::default().delete(|_| unreachable!());
        let mut headers = HeaderMap::new();
        let token = "a".repeat(64);
        headers.insert(
            header::COOKIE,
            format!("__Host-zidren={token}").parse().unwrap(),
        );
        headers.insert("x-zidren-csrf", auth::csrf_for("wrong").parse().unwrap());
        let res = api.respond(&Method::DELETE, &headers, &[], true, |_| {
            panic!("unexpected context")
        });
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        headers.insert("x-zidren-csrf", auth::csrf_for(&token).parse().unwrap());
        let mut checked = false;
        let res = api.respond(&Method::DELETE, &headers, &[], true, |write| {
            checked = write;
            Err(Error::Forbidden)
        });
        assert!(checked);
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }
}
