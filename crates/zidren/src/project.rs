use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;
use zidren_compiler::{
    Contracts, Signatures, SlotIndex, compile_with_contracts, signature, validate_slots,
};
use zidren_server::{LiveSite, Site};

pub(super) const AUTH_ROUTES: &[(&str, &str)] = &[
    ("/api/auth/register", "sign_up_email"),
    ("/api/auth/login", "sign_in_email"),
    ("/api/auth/logout", "sign_out"),
    ("/api/auth/session", "session"),
];

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StateDriver {
    Memory,
    Database,
    Redis,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StaticConfig {
    #[serde(default)]
    pub paths: Vec<String>,
    #[serde(default)]
    pub relative_links: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeoConfig {
    pub site_url: String,
    #[serde(default)]
    pub sitemap: bool,
    #[serde(default)]
    pub robots: bool,
    pub twitter_card: Option<String>,
    pub image: Option<String>,
    #[serde(default)]
    pub exclude: BTreeSet<String>,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NavigationOptions {
    pub prefetch: Option<String>,
    pub transition_ms: Option<u16>,
}
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Hybrid {
    pub paths: BTreeSet<String>,
    pub revalidate: u64,
    pub data: BTreeMap<String, PathBuf>,
}

#[derive(Deserialize)]
pub struct Config {
    #[serde(default)]
    pub hybrid: Hybrid,
    #[serde(default)]
    pub navigation_options: NavigationOptions,
    #[serde(default)]
    pub strict_links: bool,
    #[serde(default)]
    pub openapi: bool,
    #[serde(default)]
    pub islands: BTreeMap<String, String>,
    pub seo: Option<SeoConfig>,
    #[serde(default, rename = "static")]
    pub static_site: StaticConfig,
    pub state: Option<StateDriver>,
    pub name: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_navigation")]
    pub navigation: bool,
    #[serde(default)]
    pub render: Option<String>,
}
fn default_port() -> u16 {
    3000
}
fn default_navigation() -> bool {
    true
}
pub fn config(root: &Path) -> Result<Config> {
    let s = fs::read_to_string(root.join("zidren.toml"))
        .context("Missing zidren.toml. Run this command in a Zidren project.")?;
    toml::from_str(&s).context("Invalid zidren.toml")
}

pub(crate) fn files(root: &Path) -> Result<Vec<PathBuf>> {
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut list = vec![];
    for entry in WalkDir::new(root)
        .follow_root_links(false)
        .sort_by_file_name()
    {
        let entry = entry?;
        if entry.file_type().is_file() {
            list.push(entry.into_path())
        }
    }
    Ok(list)
}
pub(crate) fn relative(base: &Path, path: &Path) -> Result<String> {
    Ok(path
        .strip_prefix(base)?
        .to_str()
        .context("Expected UTF-8 filenames")?
        .replace('\\', "/"))
}

pub(crate) fn public_route(dir: &str) -> Result<String> {
    let mut parts = Vec::new();
    for part in dir.split('/') {
        if let Some(group) = part.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
            ensure!(
                !group.is_empty()
                    && group
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_')),
                "Invalid route group {part}"
            );
        } else {
            parts.push(part);
        }
    }
    let route = format!("/{}", parts.join("/"));
    validate_pattern(&route)?;
    Ok(route)
}

fn validate_pattern(route: &str) -> Result<()> {
    let mut seen = BTreeSet::new();
    for segment in route.split('/') {
        if let Some(name) = segment.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            ensure!(
                !name.is_empty()
                    && !name.as_bytes()[0].is_ascii_digit()
                    && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    && seen.insert(name),
                "Invalid or repeated parameter in {route}"
            );
        } else {
            ensure!(
                !segment.contains(['[', ']', '?', '#']),
                "Invalid route {route}"
            )
        }
    }
    Ok(())
}

pub(crate) fn email_templates(
    root: &Path,
) -> Result<BTreeMap<String, zidren_runtime::MailTemplate>> {
    let dir = root.join("app/emails");
    let mut result = BTreeMap::new();
    for path in files(&dir)? {
        if path.extension().is_none_or(|v| v != "zidren") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .context("Expected UTF-8 mail template name")?;
        ensure!(
            path.parent() == Some(dir.as_path()) && zidren_runtime::MailTemplate::valid_name(name),
            "Use app/emails/<name>.zidren with letters, numbers, underscores or hyphens"
        );
        let file = relative(root, &path)?;
        let source = fs::read_to_string(&path)?;
        let props = signature(&file, &source)?
            .into_iter()
            .map(|(key, spec)| (key, spec.default.is_none()))
            .collect();
        let unit = zidren_compiler::compile(&file, &source, &Signatures::new())?;
        result.insert(
            name.to_owned(),
            zidren_runtime::MailTemplate {
                props,
                css: unit.css,
                ops: unit.ops,
            },
        );
    }
    Ok(result)
}

// Markdown is trusted project source. Preserve component tags, but keep
// prose and code examples from being interpreted as template expressions.
fn markdown_page(text: &str) -> String {
    use pulldown_cmark::{Event, Options, Parser, html};
    let mut html = String::new();
    let parser = Parser::new_ext(text, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH);
    let events = parser.map(|event| {
        let escape = |text: &str| {
            zidren_runtime::escape(text)
                .replace('{', "&#123;")
                .replace('}', "&#125;")
        };
        match event {
            Event::Text(text) if text.contains(['{', '}']) => Event::Html(escape(&text).into()),
            Event::Code(text) => {
                Event::InlineHtml(format!("<code>{}</code>", escape(&text)).into())
            }
            other => other,
        }
    });
    html::push_html(&mut html, events);
    html
}

pub fn load(root: &Path) -> Result<Site> {
    load_for_target(root, false)
}

pub(super) fn load_for_target(root: &Path, serverless: bool) -> Result<Site> {
    let config = config(root)?;
    let default_mode = config
        .render
        .as_deref()
        .unwrap_or("hybrid")
        .parse()
        .map_err(|e: &str| anyhow::anyhow!("zidren.toml: {e}"))?;
    let mut site = Site {
        title: config.name,
        navigation: config.navigation,
        ..Site::default()
    };
    let global = root.join("app/global.css");
    if global.try_exists()? {
        site.styles = fs::read_to_string(&global).context("Cannot read app/global.css")?;
        if crate::tailwind::enabled(&site.styles) {
            site.styles = crate::tailwind::compile(&root.join("app"))
                .context("Cannot compile Tailwind CSS in app/global.css")?;
        }
        ensure!(
            !site.styles.to_ascii_lowercase().contains("</style"),
            "Unsafe closing style tag in app/global.css"
        );
    }
    for path in files(&root.join("app/locales"))? {
        if path.extension().is_none_or(|s| s != "toml") {
            continue;
        }
        let tag = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Expected locale name")?;
        ensure!(
            tag.split('-').all(|part| (1..=8).contains(&part.len())
                && part.bytes().all(|c| c.is_ascii_alphanumeric()))
                && tag.as_bytes()[0].is_ascii_alphabetic(),
            "Invalid locale {tag}"
        );
        let messages = toml::from_str(&fs::read_to_string(&path)?)
            .with_context(|| path.display().to_string())?;
        ensure!(
            site.locales.insert(tag.into(), messages).is_none(),
            "Duplicate locale {tag}"
        );
    }
    let mut signatures = Signatures::new();
    let mut sources = BTreeMap::new();
    let mut graph = BTreeMap::new();
    let routes = root.join("app/routes");
    let mut backend =
        root.join("app/middleware.rs").exists() || root.join("app/realtime.rs").exists();
    let components = root.join("app/components");
    let images = root.join("app/images");
    for path in files(&components)?.into_iter().chain(files(&images)?) {
        let image = path.starts_with(&images);

        if !image && path.extension().is_none_or(|v| v != "zidren") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|v| v.to_str())
            .context("Invalid component name")?;
        ensure!(
            name.starts_with(|c: char| c.is_ascii_uppercase())
                && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'),
            "Component filenames must be PascalCase: {name}"
        );
        let file = relative(root, &path)?;
        let src = if image {
            crate::images::component(&path, name, &mut site).with_context(|| file.clone())?
        } else {
            fs::read_to_string(&path)?
        };
        ensure!(
            signatures
                .insert(name.to_string(), signature(&file, &src)?)
                .is_none(),
            "Duplicate component {name}"
        );
        sources.insert(name.to_owned(), (file, src));
    }
    let mut page_dirs = BTreeMap::new();
    let mut contracts = Contracts::default();
    for path in files(&routes)? {
        backend |= path.ends_with("server.rs") || path.ends_with("api.rs");
        if path.ends_with("api.rs") {
            let route = public_route(&relative(&routes, path.parent().unwrap())?)?;
            ensure!(
                !matches!(route.as_str(), "/_zidren/events" | "/_zidren/csrf"),
                "Reserved API route {route}"
            );
            contracts
                .insert_project(&route, &fs::read_to_string(&path)?, root, &path)
                .with_context(|| path.display().to_string())?;
            site.routes.push(route);
            continue;
        }
        if !path.ends_with("page.md") && path.extension().is_none_or(|v| v != "zidren") {
            continue;
        }
        let filename = relative(&routes, &path)?;
        let dir = filename.rsplit_once('/').map_or("", |(dir, _)| dir);
        let key = match filename.rsplit('/').next().unwrap() {
            "page.zidren" | "page.md" => {
                let route = public_route(dir)?;
                page_dirs.insert(route.clone(), dir.to_owned());
                site.routes.push(route.clone());
                route
            }
            "loading.zidren" | "error.zidren" | "404.zidren" | "500.zidren"
                if !dir.is_empty()
                    || matches!(
                        path.file_stem().and_then(|s| s.to_str()),
                        Some("loading" | "error")
                    ) =>
            {
                let kind = match path.file_stem().and_then(|s| s.to_str()) {
                    Some("loading") => "loading",
                    Some("404") => "404",
                    _ => "500",
                };
                let key = if dir.is_empty() && kind == "500" {
                    kind.to_owned()
                } else {
                    format!("!{kind}{}", public_route(dir)?)
                };
                ensure!(!sources.contains_key(&key), "Duplicate fallback {filename}");
                if kind != "loading" {
                    page_dirs.insert(key.clone(), dir.to_owned());
                }
                key
            }
            "layout.zidren" => format!("@{dir}"),
            "404.zidren" | "500.zidren" if dir.is_empty() => filename[..3].to_owned(),
            _ => bail!("Unknown route file: {filename}"),
        };
        let file = relative(root, &path)?;
        let source = fs::read_to_string(&path)?;
        let source = if path.ends_with("page.md") {
            markdown_page(&source)
        } else {
            source
        };
        ensure!(
            signature(&file, &source)?.is_empty(),
            "{file}: route files cannot require props"
        );
        ensure!(
            !sources.contains_key(&key),
            "Conflicting routes or fallback at {file}"
        );
        sources.insert(key, (file, source));
    }
    ensure!(
        !site.routes.is_empty(),
        "Add app/routes/page.zidren or app/routes/api.rs to create your first route"
    );
    site.routes
        .sort_by(|a, b| zidren_router::priority(a).cmp(&zidren_router::priority(b)));
    for pair in site.routes.windows(2) {
        ensure!(
            zidren_router::priority(&pair[0]) != zidren_router::priority(&pair[1]),
            "Conflicting routes {} and {}",
            pair[0],
            pair[1]
        )
    }
    // Native database projects keep their existing server-rendered auth.
    contracts.http_forms =
        serverless || (contracts.async_http && config.state != Some(StateDriver::Database));
    let mut forms = BTreeMap::new();
    let mut css = BTreeMap::new();
    let mut uploads = BTreeMap::new();
    let mut auth = BTreeMap::new();
    let mut organizations = BTreeMap::new();
    let mut audit_logs = BTreeSet::new();
    let mut invitation_lists = BTreeSet::new();
    let mut passkey_lists = BTreeSet::new();
    let mut session_lists = BTreeSet::new();
    let mut subscription_lists = BTreeSet::new();
    let mut plan_lists = BTreeSet::new();
    let mut credit_reads = BTreeSet::new();
    let mut invoice_lists = BTreeSet::new();
    let mut slots = SlotIndex::new();
    let mut slot_calls = Vec::new();
    for (name, (file, source)) in sources {
        let unit = compile_with_contracts(&file, &source, &signatures, &contracts)?;
        if !unit.http_actions.is_empty() {
            forms.insert(name.clone(), unit.http_actions);
        }
        if signatures.contains_key(&name) {
            slots.insert(name.clone(), unit.slots);
        }
        if !unit.slot_uses.is_empty() {
            slot_calls.push((file, source, unit.slot_uses));
        }
        if let Some(details) = unit.reads_organizations {
            organizations.insert(name.clone(), details);
        }
        if unit.reads_organization_audit {
            audit_logs.insert(name.clone());
        }
        if unit.reads_pending_invitations {
            invitation_lists.insert(name.clone());
        }
        if unit.reads_passkeys {
            passkey_lists.insert(name.clone());
        }
        if unit.reads_sessions {
            session_lists.insert(name.clone());
        }
        if unit.reads_subscriptions {
            subscription_lists.insert(name.clone());
        }
        if unit.reads_plans {
            plan_lists.insert(name.clone());
        }
        if unit.reads_credits {
            credit_reads.insert(name.clone());
        }
        if unit.reads_invoices {
            invoice_lists.insert(name.clone());
        }
        if !unit.uploads.is_empty() {
            uploads.insert(name.clone(), unit.uploads);
        }
        if let Some(actions) = unit.auth {
            auth.insert(name.clone(), actions);
        }
        if name.starts_with('/') {
            site.render_modes
                .insert(name.clone(), unit.render.unwrap_or(default_mode));
        }
        graph.insert(name.clone(), unit.refs);
        css.insert(name.clone(), unit.css);
        site.templates.insert(name, unit.ops);
    }
    for (file, source, uses) in slot_calls {
        validate_slots(&file, &source, &uses, &slots)?;
    }
    let mut done = BTreeSet::new();
    for name in graph.keys() {
        check_cycles(name, &graph, &mut vec![], &mut done)?
    }
    for path in site
        .routes
        .iter()
        .filter(|route| site.templates.contains_key(*route))
        .chain(site.templates.keys().filter(|k| {
            matches!(k.as_str(), "404" | "500") || k.starts_with("!404") || k.starts_with("!500")
        }))
    {
        let mut dir = page_dirs.get(path).map(String::as_str).unwrap_or("");
        let mut layouts = vec![];
        loop {
            let key = format!("@{dir}");
            if site.templates.contains_key(&key) {
                layouts.push(key)
            }
            if dir.is_empty() {
                break;
            }
            dir = dir.rsplit_once('/').map_or("", |(parent, _)| parent);
        }
        // Collect both branches of conditionals, including components that
        // only become visible after a form action. Preserve CSS source order.
        let mut pending = vec![path];
        pending.extend(&layouts);
        let mut used = BTreeSet::new();
        while let Some(template) = pending.pop() {
            if used.insert(template) {
                pending.extend(&graph[template]);
            }
        }
        if path.starts_with('/') {
            for name in &used {
                if let Some(details) = organizations.get(*name) {
                    *site.organization_routes.entry(path.clone()).or_default() |= *details;
                }
                if audit_logs.contains(*name) {
                    site.organization_audit_routes.insert(path.clone());
                }
                if invitation_lists.contains(*name) {
                    site.invitation_routes.insert(path.clone());
                }
                if passkey_lists.contains(*name) {
                    site.passkey_routes.insert(path.clone());
                }
                if session_lists.contains(*name) {
                    site.session_routes.insert(path.clone());
                }
                if subscription_lists.contains(*name) {
                    site.subscription_routes.insert(path.clone());
                }
                if plan_lists.contains(*name) {
                    site.plan_routes.insert(path.clone());
                }
                if credit_reads.contains(*name) {
                    site.credit_routes.insert(path.clone());
                }
                if invoice_lists.contains(*name) {
                    site.invoice_routes.insert(path.clone());
                }
                if let Some(actions) = uploads.get(*name) {
                    site.upload_routes
                        .entry(path.clone())
                        .or_default()
                        .extend(actions.iter().cloned());
                }
                if let Some(actions) = forms.get(*name) {
                    site.http_auth.extend(actions.iter().cloned());
                }
                if let Some(actions) = auth.get(*name) {
                    site.auth_routes
                        .entry(path.clone())
                        .or_default()
                        .extend(actions.iter().cloned());
                }
            }
        }
        let mut styles: String = used.into_iter().map(|name| css[name].as_str()).collect();
        if !styles.is_empty() {
            if !site.styles.is_empty() {
                styles = format!("{}\n{styles}", site.styles);
            }
            site.route_styles.insert(path.clone(), styles);
        }
        site.layouts.insert(path.clone(), layouts);
    }
    if !site.http_auth.is_empty() || (contracts.http_forms && contracts.requires_user) {
        backend = true;
        if !site.http_auth.is_empty() {
            site.assets.insert(
                "/_zidren/account.js".into(),
                (
                    "text/javascript".into(),
                    zidren_runtime::ACCOUNT_JS.to_vec(),
                ),
            );
            for (name, ops) in &mut site.templates {
                if name.starts_with('/') {
                    ops.push(zidren_runtime::Op::Html(
                        r#"<script defer src="/_zidren/account.js"></script>"#.into(),
                    ));
                }
            }
        }
        site.http_auth.insert("auth.session".into());
        for (route, method) in AUTH_ROUTES {
            if site.http_auth.contains(&format!("auth.{method}")) {
                ensure!(
                    !site.routes.iter().any(|r| r == route),
                    "Reserved API route {route}"
                );
                site.routes.push(route.to_string());
            }
        }
        site.routes
            .sort_by(|a, b| zidren_router::priority(a).cmp(&zidren_router::priority(b)));
    }
    for url in site.assets.keys() {
        ensure!(
            !site.routes.contains(url),
            "Generated image conflicts with route {url}"
        );
    }
    let public = root.join("public");
    for path in files(&public)? {
        let url = format!("/{}", relative(&public, &path)?);
        ensure!(
            !site.routes.contains(&url) && !site.assets.contains_key(&url),
            "Public file conflicts with route {url}"
        );
        let mime = mime_guess::from_path(&path)
            .first_or_octet_stream()
            .to_string();
        site.assets.insert(url, (mime, fs::read(&path)?));
    }
    // Hash once per compilation, never on a request. Image and font bytes
    // are unchanged by the release optimizer.
    for (url, (mime, bytes)) in &site.assets {
        if mime.starts_with("image/") || mime.starts_with("font/") || url.ends_with(".woff2") {
            use sha2::{Digest, Sha256};
            site.asset_tags
                .insert(url.clone(), format!("\"{:x}\"", Sha256::digest(bytes)));
        }
    }
    if !config.islands.is_empty() {
        for (name, when) in &config.islands {
            ensure!(
                signatures.contains_key(name),
                "Unknown island component {name}"
            );
            ensure!(
                matches!(when.as_str(), "visible" | "idle" | "load"),
                "Expected visible, idle or load for island {name}"
            );
        }
        site.islands = config.islands;
        let bindings = zidren_runtime::BINDINGS_JS;
        let runtime = format!(
            "export default function hydrate(root,program){{\n{bindings}\nmount(program,false,false,root);return ()=>listeners.abort();\n}}"
        );
        for (url, js) in [
            ("/_zidren/islands.js", zidren_runtime::ISLANDS_JS),
            ("/_zidren/island-runtime.js", &runtime),
        ] {
            ensure!(
                !site.assets.contains_key(url) && !site.routes.iter().any(|r| r == url),
                "Reserved island asset {url}"
            );
            site.assets.insert(
                url.into(),
                ("text/javascript".into(), js.as_bytes().to_vec()),
            );
        }
    }
    if config.openapi {
        let spec = serde_json::json!({"openapi":"3.1.0","info":{"title":site.title,"version":"1.0.0"},"paths":contracts.operations});
        let ui = r##"<!doctype html><meta charset="utf-8"><title>API reference</title><link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui.css"><div id="api"></div><script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5/swagger-ui-bundle.js"></script><script>SwaggerUIBundle({url:"/openapi.json",dom_id:"#api",validatorUrl:null})</script>"##;
        for (path, mime, bytes) in [
            (
                "/openapi.json",
                "application/json",
                serde_json::to_vec_pretty(&spec)?,
            ),
            (
                "/swagger",
                "text/html; charset=utf-8",
                ui.as_bytes().to_vec(),
            ),
        ] {
            ensure!(
                !site.assets.contains_key(path) && !site.routes.iter().any(|r| r == path),
                "OpenAPI path conflict: {path}"
            );
            site.assets.insert(path.into(), (mime.into(), bytes));
        }
    }
    let mut hints = false;
    for (file, ops) in &site.templates {
        inspect_links(config.strict_links.then_some(&site), ops, &mut hints)
            .with_context(|| format!("Invalid link in {file}"))?;
    }
    let strategy = config
        .navigation_options
        .prefetch
        .as_deref()
        .unwrap_or("none");
    ensure!(
        matches!(strategy, "hover" | "viewport" | "none"),
        "Expected hover, viewport or none in navigation_options.prefetch"
    );
    site.transition_ms = config.navigation_options.transition_ms;
    site.prefetch_public = !backend && site.auth_routes.is_empty();
    let mut screens = Vec::new();
    for key in site.templates.keys().filter(|k| k.starts_with("!loading")) {
        let page = site
            .fragment(key, &Default::default(), Default::default())
            .map_err(anyhow::Error::msg)?;
        ensure!(
            page.program.is_empty() && page.scripts.is_empty(),
            "loading.zidren must be static"
        );
        screens.push((&key[8..], page.html));
    }
    screens.sort_by_key(|(dir, _)| std::cmp::Reverse(dir.len()));
    if hints || strategy != "none" || !screens.is_empty() {
        let data = zidren_runtime::escape(&serde_json::to_string(&screens)?);
        site.hints = format!(
            r#"<script data-router="ROUTER_MODE" data-prefetch="{strategy}" data-loading="{data}">{}</script>"#,
            zidren_runtime::HINTS_JS
        );
    }
    if let Some(seo) = config.seo {
        install_seo(&mut site, seo, &config.static_site.paths)?;
    }
    for path in config.hybrid.data.keys() {
        ensure!(
            config.hybrid.paths.contains(path),
            "Add {path} to hybrid.paths before assigning data"
        );
    }
    for path in config.hybrid.paths {
        let (route, _) = site
            .resolve(&path)
            .with_context(|| format!("Unknown hybrid path {path}"))?;
        let dir = page_dirs.get(route).context("Cannot prerender an API")?;
        ensure!(
            !routes.join(dir).join("server.rs").exists()
                && !site.auth_routes.contains_key(route)
                && !site.upload_routes.contains_key(route)
                && !site.assets.contains_key(&path),
            "Only public pages without handlers can be prerendered: {path}"
        );
        let source = config.hybrid.data.get(&path);
        if let Some(file) = source {
            ensure!(
                file.components()
                    .all(|c| matches!(c, std::path::Component::Normal(_)))
                    && file.extension().is_some_and(|s| s == "json"),
                "Expected a relative JSON file for {path}"
            );
        }
        let file = source.map(|p| root.join(p));
        let html = zidren_server::Prerender::render(&site, &path, file.as_deref())
            .map_err(anyhow::Error::msg)?;
        site.prerender.insert(
            path,
            zidren_server::Prerender::new(file, config.hybrid.revalidate, html),
        );
    }
    Ok(site)
}

fn inspect_links(site: Option<&Site>, ops: &[zidren_runtime::Op], hints: &mut bool) -> Result<()> {
    use zidren_runtime::{Expr, Op, Value};
    for op in ops {
        match op {
            Op::Attr(name, _) if name.eq_ignore_ascii_case("prefetch") => *hints = true,
            Op::Attr(name, Expr::Lit(Value::Text(url)))
                if name == "href" && url.starts_with('/') && !url.starts_with("//") =>
            {
                let Some(site) = site else { continue };
                let path = zidren_router::decode(url.split(['?', '#']).next().unwrap())
                    .context("Invalid link path")?;
                ensure!(
                    site.assets.contains_key(&path) || site.resolve(&path).is_some(),
                    "Unknown href {url}"
                );
            }
            Op::Each { body, empty, .. } | Op::If(_, body, empty) | Op::Boundary(body, empty) => {
                inspect_links(site, body, hints)?;
                inspect_links(site, empty, hints)?;
            }
            Op::Slot(_, body) | Op::Select { body, .. } => inspect_links(site, body, hints)?,
            Op::Component(_, _, slots) => {
                for (_, body) in slots {
                    inspect_links(site, body, hints)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

pub(crate) fn install_sitemap(
    site: &mut Site,
    exclude: &BTreeSet<String>,
    candidates: &BTreeSet<String>,
) {
    let mut urls = BTreeSet::new();
    for path in candidates {
        let Some((route, params)) = site.resolve(path) else {
            continue;
        };
        if !site.templates.contains_key(route) || exclude.contains(route) || exclude.contains(path)
        {
            continue;
        }
        if let Some(url) = site.seo.route_url(route, &params) {
            urls.insert(url);
        }
    }
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for url in urls {
        xml.push_str(&format!(
            "  <url><loc>{}</loc></url>\n",
            zidren_runtime::escape(&url)
        ));
    }
    xml.push_str("</urlset>\n");
    site.assets.insert(
        "/sitemap.xml".into(),
        ("application/xml; charset=utf-8".into(), xml.into_bytes()),
    );
}

fn install_seo(site: &mut Site, config: SeoConfig, paths: &[String]) -> Result<()> {
    let base = config.site_url.trim_end_matches('/');
    ensure!(
        !base.starts_with('/')
            && !config.site_url.contains('?')
            && zidren_runtime::seo_url(&config.site_url),
        "seo.site_url must be an absolute HTTP(S) URL without query or fragment"
    );
    if let Some(card) = config.twitter_card {
        ensure!(
            matches!(card.as_str(), "summary" | "summary_large_image"),
            "Invalid seo.twitter_card"
        );
        site.seo.twitter_card = card;
    }
    if let Some(image) = config.image {
        ensure!(zidren_runtime::seo_url(&image), "Invalid seo.image URL");
        site.seo.image = image;
    }
    site.seo.site_url = base.to_owned();
    if config.sitemap && !site.assets.contains_key("/sitemap.xml") {
        ensure!(
            !site.routes.iter().any(|r| r == "/sitemap.xml"),
            "Route conflicts with seo.sitemap"
        );
        let mut candidates: BTreeSet<_> = paths.iter().cloned().collect();
        for route in &site.routes {
            if !route.contains('[') {
                candidates.insert(route.clone());
            } else if route.contains("[locale]") && !route.replace("[locale]", "").contains('[') {
                for locale in site.locales.keys() {
                    candidates.insert(route.replace("[locale]", locale));
                }
            }
        }
        install_sitemap(site, &config.exclude, &candidates);
    }
    if config.robots && !site.assets.contains_key("/robots.txt") {
        ensure!(
            !site.routes.iter().any(|r| r == "/robots.txt"),
            "Route conflicts with seo.robots"
        );
        let mut robots = String::from("User-agent: *\nAllow: /\n");
        if site.assets.contains_key("/sitemap.xml") {
            robots.push_str(&format!("Sitemap: {base}/sitemap.xml\n"));
        }
        site.assets.insert(
            "/robots.txt".into(),
            ("text/plain; charset=utf-8".into(), robots.into_bytes()),
        );
    }
    Ok(())
}
fn check_cycles<'a>(
    name: &'a str,
    graph: &'a BTreeMap<String, BTreeSet<String>>,
    stack: &mut Vec<&'a str>,
    done: &mut BTreeSet<&'a str>,
) -> Result<()> {
    if done.contains(name) {
        return Ok(());
    }
    ensure!(
        !stack.contains(&name),
        "Circular component: {} -> {name}",
        stack.join(" -> ")
    );
    stack.push(name);
    for child in &graph[name] {
        check_cycles(child, graph, stack, done)?
    }
    stack.pop();
    done.insert(name);
    Ok(())
}

use notify::{RecursiveMode, Watcher};
use std::sync::{Arc, mpsc};
use std::time::Duration;
pub fn live(root: PathBuf) -> Result<(LiveSite, notify::RecommendedWatcher)> {
    let state = LiveSite::new(compile(&root));
    let watcher = watch(root, state.clone())?;
    Ok((state, watcher))
}
fn compile(root: &Path) -> Result<Arc<Site>, String> {
    match load(root) {
        Ok(mut site) => {
            site.dev_revision = Some(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
            );
            println!("Compiled {} routes", site.routes.len());
            Ok(Arc::new(site))
        }
        Err(e) => {
            eprintln!("{e:#}");
            Err(format!("{e:#}"))
        }
    }
}
fn watch(root: PathBuf, state: LiveSite) -> Result<notify::RecommendedWatcher> {
    let (tx, rx) = mpsc::channel();
    let images = root.join("app/images");
    let root_locales = root.join("app/locales");
    let mut watcher =
        notify::recommended_watcher(move |result: notify::Result<notify::Event>| match result {
            Ok(event)
                if !event.kind.is_access()
                    && event.paths.iter().any(|p| {
                        p.ends_with("zidren.toml")
                            || p.extension().is_some_and(|s| s == "css")
                            || p.starts_with(root_locales.as_path())
                            || p.starts_with(&images)
                            || p.ends_with("page.md")
                            || p.extension().is_some_and(|s| s == "zidren")
                            || p.components().any(|part| part.as_os_str() == "public")
                    }) =>
            {
                let _ = tx.send(());
            }
            Err(e) => eprintln!("File watcher: {e}"),
            _ => (),
        })?;
    watcher.watch(&root, RecursiveMode::NonRecursive)?;
    for folder in ["app", "public"] {
        let dir = root.join(folder);
        if dir.is_dir() {
            watcher.watch(&dir, RecursiveMode::Recursive)?;
        }
    }
    std::thread::spawn(move || {
        while rx.recv().is_ok() {
            std::thread::sleep(Duration::from_millis(100));
            while rx.try_recv().is_ok() {}
            let next = compile(&root);
            state.send_replace(next).ok();
        }
    });
    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_and_checked_routes() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("app/routes/items/[id]")).unwrap();
        fs::create_dir_all(root.join("app/components")).unwrap();
        fs::write(
            root.join("app/components/Card.zidren"),
            "<strong>Hello</strong>",
        )
        .unwrap();
        fs::write(root.join("app/routes/items/[id]/page.zidren"), "<main/>").unwrap();
        fs::write(root.join("zidren.toml"), "name='Docs'\nstrict_links=true").unwrap();
        let file = root.join("app/routes/page.md");
        fs::write(
            &file,
            "# Demo\n\n<Card />\n\n[Guide](/items/45)\n\n~~~rust\nfn main() {}\n~~~",
        )
        .unwrap();
        let site = load(root).unwrap();
        let page = site
            .fragment("/", &Default::default(), Default::default())
            .unwrap();
        assert!(page.html.contains("Hello</strong>") && page.html.contains("&#123;&#125;"));
        fs::write(&file, "[Bad](/missing)").unwrap();
        assert!(load(root).is_err());
    }

    #[test]
    fn prefetch_examples_do_not_enable_navigation_scripts() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("app/routes")).unwrap();
        fs::write(root.join("zidren.toml"), "name='Docs'\nrender='server'").unwrap();
        let page = root.join("app/routes/page.zidren");
        fs::write(&page, r#"<code>prefetch="hover"</code>"#).unwrap();
        assert!(load(root).unwrap().hints.is_empty());
        fs::write(
            &page,
            r#"{#if true}<a href="/news" prefetch="hover">News</a>{/if}"#,
        )
        .unwrap();
        assert!(!load(root).unwrap().hints.is_empty());
    }

    #[test]
    fn localized_routes_validate_tags_and_escape_messages() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("app/routes/[locale]")).unwrap();
        fs::create_dir_all(root.join("app/locales")).unwrap();
        fs::write(root.join("zidren.toml"), "name='demo'").unwrap();
        fs::write(root.join("app/locales/ro.toml"), "hello='Salut <Ana>'").unwrap();
        fs::write(root.join("app/locales/en.toml"), "hello='Hello'").unwrap();
        fs::write(
            root.join("app/routes/[locale]/page.zidren"),
            r#"<p>{t("hello")} {t("missing")}</p>"#,
        )
        .unwrap();
        let site = load(root).unwrap();
        assert!(site.resolve("/de").is_none());
        for (locale, text) in [("ro", "Salut &lt;Ana&gt;"), ("en", "Hello")] {
            let (route, params) = site.resolve(&format!("/{locale}")).unwrap();
            let fragment = site.fragment(route, &params, Default::default()).unwrap();
            assert_eq!(fragment.lang.as_deref(), Some(locale));
            assert!(fragment.html.ends_with(&format!(">{text} missing</p>")));
        }
    }

    #[test]
    fn client_navigation_is_enabled_unless_disabled() {
        for (setting, expected) in [
            ("", true),
            ("navigation = true", true),
            ("navigation = false", false),
        ] {
            let config: Config = toml::from_str(&format!("name = 'demo'\n{setting}")).unwrap();
            assert_eq!(config.navigation, expected);
        }
    }
}
