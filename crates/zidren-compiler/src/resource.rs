use super::{Parser, expression};
use anyhow::Result;
use syn::{LitInt, LitStr, Token, parse::ParseStream, parse::Parser as _};
use zidren_runtime::{Expr, Op};

// Script declarations normally end at a newline. Only extend a resource call
// through its closing parenthesis, ignoring punctuation inside the URL.
pub(super) fn statement(source: &str) -> &str {
    let line = source.lines().next().unwrap_or_default();
    let Some((_, rhs)) = line.strip_prefix("let ").and_then(|s| s.split_once('=')) else {
        return line;
    };
    let Some(args) = rhs.trim_start().strip_prefix("resource(") else {
        return line;
    };
    let offset = line.len() - args.len();
    let mut quoted = false;
    let mut escape = false;
    for (i, ch) in source[offset..].char_indices() {
        match ch {
            _ if escape => escape = false,
            '\\' if quoted => escape = true,
            '"' => quoted = !quoted,
            ')' if !quoted => {
                let end = offset + i + 1;
                return &source[..end + source[end..].find('\n').unwrap_or(source.len() - end)];
            }
            _ => {}
        }
    }
    line
}

fn arguments(input: ParseStream<'_>) -> syn::Result<(String, u32, u32, Option<u32>)> {
    let path = input.parse::<LitStr>()?.value();
    if input.is_empty() {
        return Ok((path, 0, 0, None));
    }
    input.parse::<Token![,]>()?;
    if input.peek(LitInt) {
        return Ok((path, input.parse::<LitInt>()?.base10_parse()?, 0, None));
    }
    let options;
    syn::braced!(options in input);
    let mut cache = None;
    let mut debounce = None;
    let mut poll = None;
    while !options.is_empty() {
        let name = options.parse::<syn::Ident>()?;
        let target = match name.to_string().as_str() {
            "cache" => &mut cache,
            "debounce" => &mut debounce,
            "poll" => &mut poll,
            _ => {
                return Err(syn::Error::new(
                    name.span(),
                    "Expected cache, debounce or poll",
                ));
            }
        };
        if target.is_some() {
            return Err(syn::Error::new(name.span(), "Duplicate resource option"));
        }
        options.parse::<Token![:]>()?;
        let number = options.parse::<LitInt>()?;
        let value = number.base10_parse::<u32>()?;
        if name == "debounce" && value > i32::MAX as u32 {
            return Err(syn::Error::new(
                number.span(),
                "Debounce exceeds the browser timer range",
            ));
        }
        if name == "poll" && !(1000..=i32::MAX as u32).contains(&value) {
            return Err(syn::Error::new(
                number.span(),
                "Poll interval must be 1000 to 2147483647 milliseconds",
            ));
        }
        *target = Some(value);
        if options.is_empty() {
            break;
        }
        options.parse::<Token![,]>()?;
    }
    Ok((path, cache.unwrap_or(0), debounce.unwrap_or(0), poll))
}

impl Parser<'_> {
    pub(super) fn resource(&mut self, key: &str, args: &str) -> Result<(Op, Option<u32>)> {
        let (path, ttl, debounce, poll) = arguments.parse_str(args).map_err(|e| self.error(e))?;
        if !zidren_runtime::local_path(&path) || path.starts_with("/_zidren/") {
            return Err(self.error("Expected a local application API path"));
        }
        let mut inputs = Vec::new();
        let mut rest = path.as_str();
        while let Some((prefix, tail)) = rest.split_once('{') {
            let Some((name, suffix)) = tail.split_once('}') else {
                return Err(self.error("Unclosed resource parameter"));
            };
            if prefix.contains('}') || !expression::ident(name) || !self.known.contains(name) {
                return Err(self.error(format!(
                    "Expected a declared binding in resource parameter '{{{name}}}'"
                )));
            }
            inputs.push(Expr::Var(name.into()));
            rest = suffix;
        }
        if rest.contains('}') {
            return Err(self.error("Unexpected '}' in resource path"));
        }
        self.types.resource(key, &path);
        if inputs.is_empty() && debounce == 0 {
            return Ok((Op::Resource(key.into(), path, false, ttl), poll));
        }
        if path[1..]
            .split(['/', '?'])
            .next()
            .unwrap_or_default()
            .contains('{')
        {
            return Err(self.error("Keep the first path segment of a resource fixed"));
        }
        Ok((
            Op::ReactiveResource(key.into(), path, inputs, ttl, debounce),
            poll,
        ))
    }
}
