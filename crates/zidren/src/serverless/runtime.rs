extern crate self as zidren_actions;

pub use serde_json::{Value as Data, json};
pub use zidren_runtime::{Params, Query};

pub struct Context {
    session: request_auth::RequestAuth,
    pub params: Params,
    pub query: Query,
}
pub type HttpContext = Context;
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Invalid(String),
    Fields(Params),
    BadJson,
    Forbidden,
    NotFound,
    Method,
    RateLimited,
    Internal(String),
}

pub fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

fn bad_fields() -> Error {
    invalid("Check the submitted fields.")
}

fn decode<T: serde::de::DeserializeOwned>(body: &str) -> Result<T> {
    serde_json::from_str(body).map_err(|error| {
        if error.is_data() {
            bad_fields()
        } else {
            Error::BadJson
        }
    })
}

fn encode(value: impl serde::Serialize) -> Result<String> {
    serde_json::to_string(&value).map_err(|e| Error::Internal(e.to_string()))
}

async fn dispatch(ctx: &mut Context, method: &str, path: &str, body: &str) -> Result<String> {
    let routes: [&str; /* count */] = /* routes */;
    let routes = routes.map(String::from);
    let path = zidren_router::decode(path).ok_or(Error::NotFound)?;
    let (route, params) = zidren_router::resolve(&routes, &path).ok_or(Error::NotFound)?;
    ctx.params = params;
    let ctx = &*ctx;
    match route {
        /* methods */
        _ => Err(Error::NotFound),
    }
}

async fn respond(method: &str, path: &str, query: &str, body: &str, cookies: &str, secure: bool) -> (u16, String, Option<String>) {
    let mut ctx = Context {
        params: Params::new(),
        query: Query::parse(query),
        session: request_auth::RequestAuth::new(cookies, secure),
    };
    let (status, data) = match dispatch(&mut ctx, method, path, body).await {
        Ok(data) if method == "POST" => (201, data),
        Ok(data) => (200, data),
        Err(Error::Fields(fields)) => (422, json!({"errors": fields}).to_string()),
        Err(error) => {
            let (code, message) = match error {
                Error::Invalid(message) => (422, message),
                Error::BadJson => (400, "Invalid JSON.".into()),
                Error::NotFound => (404, "Not found.".into()),
                Error::Method => (405, "Method not allowed.".into()),
                Error::Forbidden => (403, "Forbidden.".into()),
                Error::RateLimited => (429, "Too many requests.".into()),
                _ => (500, "Internal server error.".into()),
            };
            (code, json!({"error": message}).to_string())
        }
    };
    let cookie = ctx.session.output.into_inner().filter(|_| status < 400);
    (status, data, cookie)
}
