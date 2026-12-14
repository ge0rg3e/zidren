use super::{Bindings, Expr, Parser, Value, expression};
use anyhow::{Result, ensure};
use std::collections::BTreeSet;
use syn::{Ident, LitInt, LitStr, Token, parse::ParseStream, parse::Parser as _};

// Keep multiline calls and delimiters inside strings in the same statement.
pub(super) fn statements() -> impl FnMut(char) -> bool {
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    move |c| {
        match c {
            _ if escaped => escaped = false,
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '(' | '[' | '{' if !quoted => depth += 1,
            ')' | ']' | '}' if !quoted => depth = depth.saturating_sub(1),
            ';' | '\n' if depth == 0 && !quoted => return true,
            _ => {}
        }
        false
    }
}

fn validate(path: &str) -> Result<()> {
    let route = if zidren_runtime::local_path(path) {
        path
    } else {
        let (_, tail) = path
            .split_once("://")
            .ok_or_else(|| anyhow::anyhow!("Expected a local path or HTTPS URL"))?;
        let host = tail.split(['/', '?']).next().unwrap();
        ensure!(
            !host.is_empty()
                && !host.contains(['{', '}', '@'])
                && !path.contains(['#', '\\'])
                && !path.chars().any(|c| c.is_control() || c.is_whitespace()),
            "Use a fixed HTTP host without credentials or fragments"
        );
        let url = url::Url::parse(path)?;
        ensure!(
            path.starts_with("https://")
                || (path.starts_with("http://")
                    && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))),
            "External APIs require HTTPS except on localhost"
        );
        &tail[host.len()..]
    };
    let route = route.split('?').next().unwrap();
    let decoded =
        zidren_router::decode(route).ok_or_else(|| anyhow::anyhow!("Invalid HTTP path"))?;
    ensure!(
        decoded != "/_zidren" && !decoded.starts_with("/_zidren/"),
        "Reserved Zidren route"
    );
    Ok(())
}

/// Split the optional method after the literal without treating a ')' in
/// the URL as the end of the client declaration.
pub(super) fn client(source: &str) -> Result<(String, Option<&str>)> {
    let args = source.strip_prefix("http(").unwrap();
    let (mut quote, mut escape) = (false, false);
    let end = args
        .find(|ch| {
            match ch {
                _ if escape => escape = false,
                '\\' if quote => escape = true,
                '"' => quote = !quote,
                ')' if !quote => return true,
                _ => {}
            }
            false
        })
        .ok_or_else(|| anyhow::anyhow!("Expected ')' after the HTTP URL"))?;
    let tail = args[end + 1..].trim_start();
    let method = if tail.is_empty() {
        None
    } else {
        Some(
            tail.strip_prefix('.')
                .ok_or_else(|| anyhow::anyhow!("Expected an HTTP method"))?,
        )
    };
    let literal = args[..end].trim();
    if literal.is_empty() {
        return Ok((String::new(), method));
    }
    let mut path = syn::parse_str::<LitStr>(literal)?.value();
    ensure!(!path.is_empty(), "Expected an HTTP URL");
    if !path.starts_with('/') && !path.contains("://") {
        ensure!(
            !path.split(['/', '?']).next().unwrap().contains(':'),
            "Invalid HTTP scheme"
        );
        path.insert(0, '/');
    }
    validate(&path)?;
    Ok((path, method))
}

fn object(input: ParseStream<'_>, headers: bool) -> syn::Result<Vec<(String, syn::Expr)>> {
    let fields;
    syn::braced!(fields in input);
    let mut keys = BTreeSet::new();
    let mut values = Vec::new();
    while !fields.is_empty() {
        let quoted = fields.peek(LitStr);
        let key = if quoted {
            fields.parse::<LitStr>()?.value()
        } else {
            fields.parse::<Ident>()?.to_string()
        };
        let lower = key.to_ascii_lowercase();
        if headers
            && (key.is_empty()
                || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
                || matches!(
                    lower.as_str(),
                    "cookie" | "host" | "content-type" | "content-length" | "origin" | "referer"
                )
                || lower.starts_with("x-zidren-")
                || lower.starts_with("sec-")
                || lower.starts_with("proxy-"))
        {
            return Err(fields.error("Invalid or managed HTTP header"));
        }
        if key.starts_with('$') || !keys.insert(if headers { lower } else { key.clone() }) {
            return Err(fields.error("Duplicate or reserved field"));
        }
        let expr = if quoted || fields.peek(Token![:]) {
            fields.parse::<Token![:]>()?;
            fields.parse()?
        } else {
            syn::parse_str(&key)?
        };
        values.push((key, expr));
        if !fields.is_empty() {
            fields.parse::<Token![,]>()?;
        }
    }
    Ok(values)
}

struct Call {
    path: Option<String>,
    fields: Vec<(String, syn::Expr)>,
    timeout: Option<i64>,
}

fn arguments(input: ParseStream<'_>, body: bool) -> syn::Result<Call> {
    let path = if input.peek(LitStr) {
        Some(input.parse::<LitStr>()?.value())
    } else {
        None
    };
    let mut fields = Vec::new();
    if body && !input.is_empty() {
        if path.is_some() {
            input.parse::<Token![,]>()?;
        }
        fields = object(input, false)?;
    }
    let mut timeout = None;
    if !input.is_empty() {
        if path.is_some() || body {
            input.parse::<Token![,]>()?;
        }
        let options;
        syn::braced!(options in input);
        let mut seen = BTreeSet::new();
        while !options.is_empty() {
            let name = options.parse::<Ident>()?;
            options.parse::<Token![:]>()?;
            match name.to_string().as_str() {
                kind @ ("headers" | "params") if seen.insert(kind.to_owned()) => {
                    for (key, value) in object(&options, kind == "headers")? {
                        fields.push((format!("${kind}:{key}"), value));
                    }
                }
                "timeout" if timeout.is_none() => {
                    let ms = options.parse::<LitInt>()?.base10_parse::<i32>()?;
                    if ms == 0 {
                        return Err(options.error("Expected a positive timeout in milliseconds"));
                    }
                    timeout = Some(ms.into());
                }
                _ => return Err(options.error("Expected params, headers or timeout once each")),
            }
            if !options.is_empty() {
                options.parse::<Token![,]>()?;
            }
        }
    }
    Ok(Call {
        path,
        fields,
        timeout,
    })
}

impl Parser<'_> {
    pub(super) fn http_call(&self, base: &str, method: &str) -> Result<Expr> {
        let (verb, args) = method
            .split_once('(')
            .and_then(|(verb, args)| Some((verb, args.strip_suffix(')')?)))
            .ok_or_else(|| self.error("Expected an HTTP method call"))?;
        let body = matches!(verb, "post" | "put" | "patch");
        ensure!(
            body || matches!(verb, "get" | "delete"),
            "Expected get, post, put, patch or delete"
        );
        let call = (|input: ParseStream<'_>| arguments(input, body)).parse_str(args)?;
        let path = match call.path {
            Some(path) if base.is_empty() => path,
            Some(path) => {
                ensure!(
                    !base.contains('?') && zidren_runtime::local_path(&path),
                    "Use a base URL without a query and a path starting with /"
                );
                format!("{}{path}", base.trim_end_matches('/'))
            }
            None => {
                ensure!(
                    !base.is_empty(),
                    "Supply a URL to http() or the HTTP method"
                );
                base.to_owned()
            }
        };
        validate(&path)?;
        let mut params = Vec::new();
        let mut rest = path.as_str();
        while let Some((prefix, tail)) = rest.split_once('{') {
            let (name, suffix) = tail
                .split_once('}')
                .ok_or_else(|| anyhow::anyhow!("Unclosed HTTP parameter"))?;
            ensure!(
                !prefix.contains('}') && self.known.contains(name),
                "Expected a declared HTTP parameter '{{{name}}}'"
            );
            params.push(Expr::Var(name.into()));
            rest = suffix;
        }
        ensure!(!rest.contains('}'), "Unexpected '}}' in HTTP path");
        let mut args: Bindings = vec![("$url".into(), Expr::Lit(Value::Text(path)))];
        if !params.is_empty() {
            args.push(("$params".into(), Expr::Array(params)));
        }
        if let Some(timeout) = call.timeout {
            args.push(("$timeout".into(), Expr::Lit(Value::Num(timeout))));
        }
        for (key, value) in call.fields {
            let expr = expression::lower(value, &self.known, &self.reads_auth)?;
            if self.types.has_requests() {
                self.types.infer(&expr).map_err(anyhow::Error::msg)?;
            }
            args.push((key, expr));
        }
        Ok(Expr::Invoke(verb.to_ascii_uppercase(), args))
    }
}
