use super::*;

pub(super) fn ident(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

struct Symbol<'a> {
    name: &'a str,
    detail: &'a str,
    start: usize,
    kind: u8,
}

// Keep declarations available even when the following markup is incomplete.
fn declarations(text: &str) -> Vec<Symbol<'_>> {
    let Some(script) = text.trim_start().strip_prefix("<script>") else {
        return vec![];
    };
    let mut start = text.len() - script.len();
    let mut symbols = vec![];
    for line in script
        .split("</script>")
        .next()
        .unwrap()
        .split_inclusive('\n')
    {
        let detail = line.trim();
        let pos = start + line.len() - line.trim_start().len();
        start += line.len();
        for (prefix, kind) in [
            ("let mut ", 13),
            ("let ", 14),
            ("prop mut ", 7),
            ("prop ", 7),
            ("fn ", 12),
        ] {
            if let Some(after) = detail.strip_prefix(prefix) {
                let name = after.trim_start().split(|c| !ident(c)).next().unwrap();
                if !name.is_empty() {
                    symbols.push(Symbol {
                        name,
                        detail,
                        start: pos + detail.len() - after.trim_start().len(),
                        kind,
                    });
                }
                break;
            }
        }
    }
    symbols
}

const BUILTINS: &[(&str, &str)] = &[
    (
        "params",
        "Dynamic route parameters, for example params.slug",
    ),
    (
        "query",
        "First URL query value. Missing keys return empty text.",
    ),
    (
        "query_all",
        "All values for a URL query key in request order.",
    ),
    ("data", "Data returned by the Rust load handler."),
    ("actions", "Named Rust server actions for forms."),
    (
        "auth",
        "Built-in session, providers and authentication forms.",
    ),
    ("form", "Server form state: error, success and csrf."),
    ("derived", "Compute a value from its reactive dependencies."),
    (
        "http",
        "Create a JSON HTTP client with an optional base URL.",
    ),
    (
        "bind:value",
        "Bind an input, textarea or select to mutable state.",
    ),
    ("bind:checked", "Bind a checkbox to a mutable boolean."),
    ("bind:indeterminate", "Bind the mixed state of a checkbox."),
    ("bind:open", "Bind the expanded state of a details element."),
    ("ontoggle", "Handle a details element opening or closing."),
    ("onreset", "Handle a form reset."),
    (
        "onsubmit",
        "Handle form submission. Add |preventDefault for local forms.",
    ),
    (
        "onkeydown",
        "Handle a key press. Use onkeydown:Enter to filter by key.",
    ),
    (
        "onkeyup",
        "Handle a key release. Use onkeyup:Escape to filter by key.",
    ),
    (
        "bind:group",
        "Bind radio buttons to one value or checkboxes to a list.",
    ),
    (
        "zidren:mail",
        "Set the dynamic email subject and optional plain text alternative in app/emails.",
    ),
    (
        "zidren:head",
        "Set page metadata, canonical URL and social previews.",
    ),
    (
        "zidren:options",
        "Choose server, client or hybrid rendering for this page.",
    ),
    (
        "slot",
        "Display caller content, optionally by name. Children provide the fallback.",
    ),
    (
        "zidren:fragment",
        "Group multiple children in a named slot without adding an HTML wrapper.",
    ),
];

fn component_detail(project: &Project, name: &str) -> String {
    let props = project.signatures[name]
        .iter()
        .map(|(name, spec)| {
            let prefix = if spec.mutable { "mut " } else { "" };
            match &spec.default {
                None => format!("{prefix}{name}"),
                Some(value) => format!("{prefix}{name} = {value}"),
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let mut detail = format!("component {name}({props})");
    if let Some(slots) = project.slots.get(name)
        && !slots.is_empty()
    {
        detail.push_str("\nslots: ");
        detail.push_str(&slots.iter().cloned().collect::<Vec<_>>().join(", "));
    }
    detail
}

fn call_hint(project: &Project, initializer: &str) -> Option<(String, String)> {
    let args = project.contracts.server_parameters(initializer)?;
    let signature = args
        .iter()
        .map(|(k, t)| format!("{k}: {t}"))
        .collect::<Vec<_>>()
        .join(", ");
    let names = args
        .into_iter()
        .map(|(k, _)| k)
        .collect::<Vec<_>>()
        .join(", ");
    Some((format!("call({signature})"), format!("call({names})")))
}

fn http_methods(add: &mut impl FnMut(&str, u8, &str), endpoint: bool, declaration: bool) {
    for verb in ["get", "post", "put", "patch", "delete"] {
        if declaration && verb != "get" {
            continue;
        }
        let args = match (endpoint, matches!(verb, "get" | "delete")) {
            (true, true) => "options?",
            (true, false) => "body?, options?",
            (false, true) => "url, options?",
            (false, false) => "url, body?, options?",
        };
        add(verb, 2, &format!("{verb}({args})"));
    }
}

fn completions(doc: &Document, project: &Project, at: usize, symbols: &[Symbol<'_>]) -> Json {
    let mut items = vec![];
    let prefix = &doc.text[..at];
    let mut add = |name: &str, kind: u8, detail: &str| {
        items.push(json!({"label":name,"kind":kind,"detail":detail}));
    };
    let receiver = prefix.strip_suffix('.').and_then(|expr| {
        let name = expr.rsplit(|c| !ident(c)).next()?;
        symbols.iter().find(|symbol| symbol.name == name)
    });
    let initializer = receiver
        .and_then(|symbol| symbol.detail.split_once('='))
        .map(|(_, value)| value.trim_start());
    let direct = prefix
        .strip_suffix(").")
        .and_then(|before| before.rsplit_once("http("))
        .filter(|(left, url)| {
            !left.ends_with(ident)
                && !url.contains('\n')
                && (url.trim().is_empty()
                    || (url.trim().starts_with('"') && url.trim().ends_with('"')))
        });
    if prefix.ends_with("href=\"") || prefix.ends_with("href='") {
        for route in &project.pages {
            add(route, 18, "Project page");
        }
    } else if prefix.ends_with("prefetch=\"") || prefix.ends_with("prefetch='") {
        for mode in ["hover", "viewport", "none"] {
            add(mode, 12, "Prefetch strategy");
        }
    } else if let Some((before, url)) = direct {
        http_methods(
            &mut add,
            !url.trim().is_empty(),
            before.trim_end().ends_with('='),
        );
    } else if prefix.ends_with('.')
        && (prefix.contains("server(") || prefix.contains("resource("))
        && let Some(fields) = zidren_compiler::response_fields(
            &doc.uri,
            &doc.text,
            &project.signatures,
            &project.contracts,
            at,
        )
    {
        for (name, detail) in fields {
            add(&name, 10, &detail);
        }
    } else if receiver.is_some_and(|symbol| symbol.detail == "Request error") {
        add("message", 10, "Request error message");
        add("status", 10, "HTTP status or zero for a network failure");
    } else if let Some(value) = initializer
        && (value.starts_with("websocket(") || value.starts_with("sse("))
    {
        for field in ["connected", "loading", "data", "error"] {
            add(field, 10, "Realtime connection state");
        }
        if value.starts_with("websocket(") {
            add("send", 2, "Send a text message");
        }
    } else if let Some(value) = initializer
        && (value.starts_with("resource(")
            || value.starts_with("server(")
            || value.starts_with("http("))
    {
        for field in ["loading", "status", "data", "error"] {
            add(field, 10, "Request state");
        }
        if value.starts_with("http(") {
            http_methods(&mut add, !value.starts_with("http()"), false);
        } else if value.starts_with("resource(") {
            add(
                "load",
                2,
                "Load the current URL using a fresh cached result if available",
            );
            add("refresh", 2, "Fetch the current URL again");
            add(
                "invalidate",
                2,
                "Cancel pending work and clear the current result",
            );
        } else if let Some((detail, insert)) = call_hint(project, value) {
            let mut item = json!({"label":"call","kind":2,"detail":detail});
            if !doc.text[at..].starts_with(ident) && !doc.text[at..].trim_start().starts_with('(') {
                item["insertText"] = Json::String(insert);
            }
            items.push(item);
        } else {
            add("call", 2, "Call Rust with named bindings");
        }
    } else if prefix.ends_with("params.") {
        for segment in document_path_parts(doc) {
            if let Some(param) = segment.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                add(param, 10, "Route parameter");
            }
        }
    } else if prefix.ends_with("auth.session.user.") {
        for field in ["id", "email"] {
            add(field, 10, "Signed-in user");
        }
    } else if prefix.ends_with("auth.organization.transfer.") {
        for field in [
            "status",
            "id",
            "owner_email",
            "recipient_email",
            "expires_at",
        ] {
            add(field, 10, "Organization ownership transfer");
        }
    } else if prefix.ends_with("auth.organization.") {
        for field in [
            "id",
            "name",
            "role",
            "active",
            "members",
            "invitations",
            "teams",
            "transfer",
        ] {
            add(
                field,
                10,
                "Active organization (guard with auth.has_organization)",
            );
        }
    } else if prefix.ends_with("auth.two_factor_setup.") {
        for field in ["pending", "secret", "qr_path", "view_box"] {
            add(field, 10, "Pending authenticator setup");
        }
    } else if prefix.ends_with("auth.session.") {
        for field in [
            "user",
            "guest",
            "email_verified",
            "has_password",
            "two_factor_enabled",
        ] {
            add(field, 10, "Current session (guard with auth.signed_in)");
        }
    } else if prefix.ends_with("payments.") {
        add("credits", 10, "Current account's credit balance");
        add("plans", 10, "Current account's active plan aliases");
        add("has_plan", 2, "payments.has_plan(name)");
    } else if prefix.ends_with("stripe.")
        && prefix
            .trim_end_matches("stripe.")
            .trim_end()
            .ends_with("action={")
    {
        for field in zidren_compiler::STRIPE_ACTIONS {
            add(field, 3, "Stripe billing form action");
        }
    } else if prefix.ends_with("stripe.") {
        add(
            "invoices",
            10,
            "Recent finalized invoices for the current account",
        );
        add(
            "subscriptions",
            10,
            "Current account's Stripe subscriptions",
        );
    } else if prefix.ends_with("auth.") {
        if prefix
            .trim_end_matches("auth.")
            .trim_end()
            .ends_with("action={")
        {
            for field in zidren_compiler::AUTH_ACTIONS {
                add(field, 3, "Built-in POST form action");
            }
        } else {
            for field in zidren_compiler::AUTH_FIELDS {
                add(field, 10, "Built-in authentication");
            }
        }
    } else if prefix.ends_with("form.") {
        for field in ["success", "error", "errors", "csrf"] {
            add(field, 10, "Form state");
        }
    } else if prefix.ends_with('.')
        && (prefix.rfind('{') > prefix.rfind('}')
            || prefix.rfind("<script>") > prefix.rfind("</script>"))
    {
        for &(name, _, signature) in zidren_compiler::TEXT_METHODS {
            add(name, 2, signature);
        }
    } else if let Some(tag) = prefix.rsplit_once('<').map(|(_, tail)| tail)
        && !tag.contains('>')
        && tag.contains(char::is_whitespace)
        && tag.matches('{').count() == tag.matches('}').count()
    {
        let name = tag.split_whitespace().next().unwrap_or_default();
        if let Some(props) = project.signatures.get(name) {
            for (prop, spec) in props {
                if tag.split_whitespace().any(|token| {
                    token
                        .strip_prefix("bind:")
                        .unwrap_or(token)
                        .split('=')
                        .next()
                        == Some(prop)
                        || token.strip_prefix('{').and_then(|s| s.strip_suffix('}')) == Some(prop)
                }) {
                    continue;
                }
                if tag.ends_with("bind:") {
                    if name == "div" {
                        add("drag", 10, "Bind a draggable numeric value");
                    }
                    if spec.mutable {
                        add(prop, 10, "Two-way component binding");
                    }
                    continue;
                }
                if spec.mutable {
                    add(&format!("bind:{prop}"), 10, "Two-way component binding");
                }
                if let Some(value) = &spec.default {
                    add(
                        prop,
                        10,
                        &format!("Optional component prop (default: {value})"),
                    );
                } else {
                    add(prop, 10, "Required component prop");
                }
            }
        } else if tag.ends_with("onkeydown:") || tag.ends_with("onkeyup:") {
            for key in zidren_compiler::KEYS {
                add(key, 12, "Keyboard event filter");
            }
        } else if let Some(spec) = tag.split_whitespace().next_back()
            && spec.starts_with("on")
            && spec.ends_with('|')
        {
            let event = spec.split([':', '|']).next().unwrap();
            let keyboard = matches!(event, "onkeydown" | "onkeyup");
            let modifiers = zidren_compiler::EVENT_MODIFIERS
                .iter()
                .chain(zidren_compiler::KEY_MODIFIERS.iter().filter(|_| keyboard));
            for modifier in modifiers {
                if !spec.split('|').any(|flag| flag == *modifier) {
                    add(modifier, 14, "Event modifier");
                }
            }
        } else if tag.ends_with("bind:") {
            if name == "div" {
                add("drag", 10, "Bind a draggable numeric value");
            }
            if matches!(name, "input" | "select" | "textarea") {
                add("value", 10, "Bind a form value");
            }
            if name == "input" {
                add("checked", 10, "Bind a checkbox");
                add("indeterminate", 10, "Bind the mixed state of a checkbox");
                add("group", 10, "Bind radio buttons or checkboxes");
            }
            if name == "details" {
                add("open", 10, "Bind the expanded state");
            }
        } else if tag.ends_with("class:") {
            for symbol in symbols.iter().filter(|s| s.kind != 12) {
                add(symbol.name, 6, "Toggle this class using a boolean binding");
            }
        } else {
            let attrs: &[&str] = match name {
                "a" => &[
                    "href",
                    "prefetch",
                    "data-reload",
                    "data-preserve-scroll",
                    "target",
                    "rel",
                    "class",
                    "id",
                    "onclick",
                ],
                "zidren:mail" => &["subject", "text"],
                "zidren:head" => &[
                    "title",
                    "description",
                    "markdown",
                    "canonical",
                    "image",
                    "type",
                ],
                "zidren:options" => &["render"],
                "zidren:fragment" => &["slot"],
                "slot" => &["name"],
                _ => &[
                    "class",
                    "class:",
                    "id",
                    "onclick",
                    "onchange",
                    "oninput",
                    "onfocus",
                    "onblur",
                    "ondblclick",
                    "oncontextmenu",
                    "onkeydown",
                    "onkeyup",
                    "bind:value",
                    "bind:checked",
                ],
            };
            for attr in attrs {
                add(attr, 10, "Attribute");
            }
            if name == "input" {
                add("bind:group", 10, "Bind radio buttons or checkboxes");
                add(
                    "bind:indeterminate",
                    10,
                    "Bind the mixed state of a checkbox",
                );
            } else if name == "details" {
                add("bind:open", 10, "Bind the expanded state");
                add("ontoggle", 10, "Handle changes to the expanded state");
            } else if name == "form" {
                add("multipart", 10, "Upload files to a server action");
                add("onreset", 10, "Handle a form reset");
                add("onsubmit", 10, "Handle form submission");
            } else if name == "progress" {
                add("data-progress", 10, "Show multipart upload progress");
            } else if name == "img" {
                add(
                    "data-preview",
                    10,
                    "Preview the selected image inside a drop zone",
                );
            } else if matches!(name, "label" | "div" | "section") {
                add(
                    "data-dropzone",
                    10,
                    "Accept files dropped onto a file input container",
                );
            } else if name == "span" {
                add(
                    "data-filename",
                    10,
                    "Display selected filenames in a drop zone",
                );
            }
        }
    } else {
        for symbol in symbols {
            add(
                symbol.name,
                if symbol.kind == 12 { 3 } else { 6 },
                symbol.detail,
            );
        }
        let email = doc.uri.contains("/app/emails/");
        for (name, detail) in BUILTINS {
            if (*name == "zidren:mail" && !email)
                || (email && matches!(*name, "zidren:head" | "zidren:options"))
            {
                continue;
            }
            add(name, 14, detail);
        }
        for name in project.components.keys() {
            add(name, 7, &component_detail(project, name));
        }
    }
    Json::Array(items)
}

fn document_path_parts(doc: &Document) -> Vec<String> {
    Url::parse(&doc.uri)
        .ok()
        .and_then(|u| u.to_file_path().ok())
        .and_then(|p| {
            p.strip_prefix(doc.root.join("app/routes"))
                .ok()
                .map(|tail| {
                    tail.iter()
                        .map(|s| s.to_string_lossy().into_owned())
                        .collect()
                })
        })
        .unwrap_or_default()
}

pub(super) fn answer(server: &Server, method: &str, params: &Json) -> Option<Json> {
    let path = document_path(params)?;
    let doc = server.open.get(&path)?;
    let project = server.projects.get(&doc.root)?;
    let text = &doc.text;
    let mut symbols = declarations(text);
    if method == "textDocument/documentSymbol" {
        return Some(Json::Array(
            symbols
                .iter()
                .map(|s| {
                    let area = range(text, s.start, s.start + s.name.len());
                    json!({"name":s.name,"kind":s.kind,"range":area,"selectionRange":area})
                })
                .collect(),
        ));
    }
    let at = offset(text, &params["position"])?;
    let file = path.to_string_lossy().replace('\\', "/");
    if text[..at].contains("{#each ") || text[..at].contains("{#await ") {
        for binding in zidren_compiler::loop_bindings_at(&file, text, &project.signatures, at) {
            symbols.push(Symbol {
                name: binding.name,
                detail: match binding.await_branch {
                    Some("then") => "Successful JSON response",
                    Some("catch") => "Request error",
                    _ if binding.is_index => "Zero-based row index",
                    _ => "Current list item",
                },
                start: binding.start,
                kind: 13,
            });
        }
    }
    if method == "textDocument/completion" {
        return Some(completions(doc, project, at, &symbols));
    }
    let word = |c| ident(c) || c == ':';
    let start = text[..at].trim_end_matches(word).len();
    let end = text.len() - text[at..].trim_start_matches(word).len();
    let start = if let Some(prefix) = ["class:", "bind:"]
        .into_iter()
        .find(|p| text[start..end].starts_with(p))
        && at >= start + prefix.len()
        && !text[end..].trim_start().starts_with(['=', '-'])
    {
        start + prefix.len()
    } else {
        start
    };
    let name = &text[start..end];
    let local = symbols.iter().find(|s| s.name == name);
    let component = project.components.get(name);
    if method == "textDocument/definition" {
        if let Some(local) = local {
            return Some(
                json!({"uri":doc.uri,"range":range(text,local.start,local.start+name.len())}),
            );
        }
        let uri = Url::from_file_path(component?).ok()?;
        return Some(json!({"uri":uri.as_str(),"range":range("",0,0)}));
    }
    let detail = if name == "call"
        && let Some(prefix) = text[..start].strip_suffix('.')
        && let Some(receiver) = prefix.rsplit(|c| !ident(c)).next()
        && let Some(binding) = symbols.iter().find(|s| s.name == receiver)
        && let Some((_, initializer)) = binding.detail.split_once('=')
        && let Some((signature, _)) = call_hint(project, initializer)
    {
        format!("{receiver}.{signature}")
    } else if text[..start].ends_with('.')
        && text[end..].trim_start().starts_with('(')
        && let Some((_, _, signature)) = zidren_compiler::TEXT_METHODS
            .iter()
            .find(|(method, _, _)| *method == name)
    {
        signature.to_string()
    } else if let Some(local) = local {
        local.detail.to_owned()
    } else if component.is_some() {
        component_detail(project, name)
    } else {
        BUILTINS.iter().find(|(k, _)| *k == name)?.1.to_string()
    };
    Some(json!({"contents":{"kind":"plaintext","value":detail},"range":range(text,start,end)}))
}
