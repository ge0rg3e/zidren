use http_body_util::{BodyExt, Limited};
use vercel_runtime::{Request, Response, run, service_fn};

#[tokio::main]
async fn main() -> std::result::Result<(), vercel_runtime::Error> {
    run(service_fn(handler)).await
}

async fn handler(req: Request) -> std::result::Result<Response<String>, vercel_runtime::Error> {
    let (parts, input) = req.into_parts();
    let method = parts.method.as_str();
    let path = parts.uri.path();
    /* pages */
    let header = |name: &str| {
        parts
            .headers
            .get(name)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
    };
    let response = Response::builder()
        .header("cache-control", "no-store")
        .header("content-type", "application/json");
    let fail = |status: u16, message: &str| {
        Response::builder()
            .status(status)
            .header("content-type", "application/json")
            .body(json!({"error":message}).to_string())
            .map_err(Into::into)
    };
    if path == "/_zidren/csrf" {
        if method != "GET" || header("x-zidren-request") != "1" {
            return fail(403, "Forbidden.");
        }
        let csrf = uuid::Uuid::new_v4().to_string();
        return Ok(response
            .header(
                "set-cookie",
                format!("zidren_csrf={csrf}; Path=/; HttpOnly; Secure; SameSite=Strict"),
            )
            .body(json!({"csrf":csrf}).to_string())?);
    }
    if !matches!(method, "GET" | "HEAD") {
        let token = header("x-zidren-csrf");
        let cookie = format!("zidren_csrf={token}");
        if token.is_empty()
            || !header("cookie")
                .split(';')
                .any(|pair| pair.trim() == cookie)
        {
            return fail(403, "Forbidden.");
        }
    }
    if matches!(method, "POST" | "PUT" | "PATCH")
        && !header("content-type")
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .eq_ignore_ascii_case("application/json")
    {
        return fail(415, "Expected application/json.");
    }
    let Ok(data) = Limited::new(input, 1_048_576).collect().await else {
        return fail(413, "Request too large.");
    };
    let bytes = data.to_bytes();
    let Ok(body) = std::str::from_utf8(&bytes) else {
        return fail(400, "Invalid JSON.");
    };
    let verb = if method == "HEAD" { "GET" } else { method };
    let (status, json, cookie) = respond(verb, path, parts.uri.query().unwrap_or(""), body, header("cookie"), true).await;
    let response = if let Some(value) = cookie { response.header("set-cookie", value) } else { response };
    Ok(response.status(status).body(if method == "HEAD" {
        String::new()
    } else {
        json
    })?)
}
