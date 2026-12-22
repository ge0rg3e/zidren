pub mod codegen;
mod contracts;
pub use contracts::{Contracts, response_fields, server_arguments};
mod events;
mod expression;
mod http;
mod resource;
mod style;
use anyhow::{Result, anyhow};
pub use events::{EVENT_MODIFIERS, KEY_MODIFIERS, KEYS};
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use zidren_runtime::{Bindings, Expr, Op, Prop, Value};

#[derive(Debug, Default, PartialEq, Eq, Clone)]
pub struct PropSpec {
    pub mutable: bool,
    /// Source of the default expression, or None for a required prop.
    pub default: Option<String>,
}

pub type Signature = BTreeMap<String, PropSpec>;
pub type Signatures = BTreeMap<String, Signature>;

/// Text and list methods with their argument count and editor signature.
pub const TEXT_METHODS: &[(&str, usize, &str)] = &[
    (
        "at",
        1,
        "at(index) → list item or character, empty text if absent",
    ),
    ("epoch_days", 0, "epoch_days() → days since 1970-01-01"),
    (
        "month",
        1,
        "month(offset) → Gregorian month for an ISO date",
    ),
    ("trim", 0, "trim() → text"),
    ("to_lowercase", 0, "to_lowercase() → text"),
    ("to_uppercase", 0, "to_uppercase() → text"),
    ("is_empty", 0, "is_empty() → bool"),
    (
        "contains",
        1,
        "contains(text) → bool on text, contains(value) → bool on lists",
    ),
    (
        "len",
        0,
        "len() → integer (list items or Unicode characters)",
    ),
    ("join", 1, "join(separator) → text from list items"),
    ("split", 1, "split(separator) → list of text"),
    ("push", 1, "push(item) → list with an appended item"),
    (
        "remove",
        1,
        "remove(index) → list without the item at index",
    ),
    (
        "sort_by",
        1,
        "sort_by(column) → rows sorted by column index",
    ),
    ("filter_rows", 1, "filter_rows(term) → rows containing text"),
    ("reverse", 0, "reverse() → list in reverse order"),
    ("clear", 0, "clear() → empty list"),
    ("starts_with", 1, "starts_with(text) → bool"),
    ("ends_with", 1, "ends_with(text) → bool"),
];

pub const STRIPE_ACTIONS: &[&str] = &[
    "checkout",
    "portal",
    "cancel",
    "restore",
    "change_plan",
    "invoice",
    "invoice_pdf",
];

pub const AUTH_ACTIONS: &[&str] = &[
    "create_organization",
    "rename_organization",
    "switch_organization",
    "invite_member",
    "resend_invitation",
    "accept_invitation",
    "accept_pending_invitation",
    "decline_invitation",
    "revoke_invitation",
    "change_member_role",
    "request_ownership_transfer",
    "confirm_ownership_transfer",
    "accept_ownership_transfer",
    "cancel_ownership_transfer",
    "decline_ownership_transfer",
    "remove_member",
    "leave_organization",
    "create_team",
    "rename_team",
    "add_team_member",
    "remove_team_member",
    "delete_team",
    "sign_in_email",
    "sign_up_email",
    "sign_out",
    "revoke_session",
    "revoke_other_sessions",
    "request_verification",
    "verify_email",
    "request_password_reset",
    "reset_password",
    "change_password",
    "register_passkey",
    "sign_in_passkey",
    "remove_passkey",
    "begin_two_factor",
    "confirm_two_factor",
    "disable_two_factor",
    "regenerate_recovery_codes",
];
pub const AUTH_FIELDS: &[&str] = &[
    "organizations",
    "organization_audit_log",
    "pending_invitations",
    "has_organization",
    "organization",
    "signed_in",
    "session",
    "sessions",
    "providers",
    "mail_enabled",
    "mail_preview",
    "passkeys_available",
    "passkeys",
    "two_factor_available",
    "two_factor_setup",
    "recovery_codes",
];

/// Keep source offsets for editors without parsing the CLI's formatted error.
#[derive(Debug)]
pub struct Diagnostic {
    pub offset: usize,
    pub message: String,
    location: String,
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.location, self.message)
    }
}

impl std::error::Error for Diagnostic {}

pub type SlotIndex = BTreeMap<String, BTreeSet<String>>;

pub struct SlotUse {
    component: String,
    name: String,
    offset: usize,
}

/// Check after all components have been compiled, regardless of file order.
pub fn validate_slots(file: &str, source: &str, uses: &[SlotUse], index: &SlotIndex) -> Result<()> {
    for usage in uses {
        if let Some(names) = index.get(&usage.component)
            && !names.contains(&usage.name)
        {
            return Err(diagnostic(
                file,
                source,
                usage.offset,
                format!("Unknown slot '{}' on <{}>", usage.name, usage.component),
            ));
        }
    }
    Ok(())
}

fn diagnostic(file: &str, source: &str, offset: usize, message: String) -> anyhow::Error {
    let prefix = &source[..offset];
    let row = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
    let col = prefix.rsplit('\n').next().unwrap().chars().count() + 1;
    anyhow!(Diagnostic {
        offset,
        message,
        location: format!("{file}:{row}:{col}"),
    })
}

pub struct Unit {
    /// None for static templates, an empty set for read-only authentication.
    pub http_actions: BTreeSet<String>,
    pub auth: Option<BTreeSet<String>>,
    pub uploads: BTreeSet<String>,
    /// None for unrelated templates, Some(true) for the full directory.
    pub reads_organizations: Option<bool>,
    pub reads_organization_audit: bool,
    pub reads_pending_invitations: bool,
    pub reads_sessions: bool,
    pub reads_subscriptions: bool,
    pub reads_plans: bool,
    pub reads_credits: bool,
    pub reads_invoices: bool,
    pub reads_passkeys: bool,
    pub render: Option<zidren_runtime::RenderMode>,
    pub ops: Vec<Op>,
    pub css: String,
    pub refs: BTreeSet<String>,
    pub slots: BTreeSet<String>,
    pub slot_uses: Vec<SlotUse>,
}
pub fn scope(name: &str) -> String {
    let hash = name.bytes().fold(0x811c9dc5u32, |h, c| {
        (h ^ u32::from(c)).wrapping_mul(0x01000193)
    });
    format!("data-z-{hash:08x}")
}

pub fn signature(file: &str, source: &str) -> Result<Signature> {
    let empty = Signatures::new();
    let mut p = Parser::new(file, source, &empty, String::new());
    p.script()?;
    Ok(p.props)
}

/// Source positions for editor navigation, measured in UTF-8 bytes.
pub struct LoopBinding<'a> {
    pub name: &'a str,
    pub start: usize,
    pub is_index: bool,
    pub await_branch: Option<&'static str>,
    end: usize,
}

/// Use the template parser so strings, comments and nested branches follow
/// the same scope rules as compilation, even while typing an expression.
pub fn loop_bindings_at<'a>(
    file: &'a str,
    source: &'a str,
    signatures: &'a Signatures,
    at: usize,
) -> Vec<LoopBinding<'a>> {
    let mut p = Parser::new(file, source, signatures, String::new());
    p.loop_bindings = Some(Vec::new());
    if p.script().is_ok() {
        let _ = p.nodes(0, true);
    }
    let mut bindings = p.loop_bindings.unwrap();
    bindings.retain(|b| b.start <= at && at < b.end);
    bindings
}

pub fn compile(file: &str, source: &str, signatures: &Signatures) -> Result<Unit> {
    compile_with_contracts(file, source, signatures, &Contracts::default())
}

pub fn compile_with_contracts(
    file: &str,
    source: &str,
    signatures: &Signatures,
    contracts: &Contracts,
) -> Result<Unit> {
    let mut p = Parser::new(file, source, signatures, scope(file));
    p.types.contracts = Some(contracts);
    let mut ops = p.script()?;
    ops.extend(p.nodes(0, true)?);
    // Unbound calls in handlers still need independent cancellation and
    // pending-write state. Their internal names cannot collide with bindings.
    ops.splice(
        0..0,
        (0..p.http_calls).map(|id| Op::Http(format!("$http{id}"))),
    );
    let mut css = String::new();
    if p.take("<style>") {
        let raw = p.until("</style>")?;
        css = style::scoped(raw, &p.scope).map_err(|e| p.error(e))?;
        p.skip();
    }
    if !p.rest().is_empty() {
        return Err(p.error("Unexpected closing tag or misplaced block"));
    }
    if std::path::Path::new(file)
        .parent()
        .is_some_and(|p| p.ends_with("app/emails"))
    {
        if !ops.iter().any(|op| matches!(op, Op::Head(_))) {
            return Err(p.error("Add <zidren:mail subject=... /> to this email"));
        }
        if p.render.is_some()
            || p.reads_auth.any.get()
            || !p.auth_actions.is_empty()
            || !mail_ops(&ops)
        {
            return Err(
                p.error("Email templates only support static markup, props, let, if and each")
            );
        }
    }
    Ok(Unit {
        uploads: p.uploads,
        http_actions: p.http_actions,
        auth: (p.reads_auth.any.get() || !p.auth_actions.is_empty()).then_some(p.auth_actions),
        reads_organizations: p.reads_auth.organizations.get(),
        reads_organization_audit: p.reads_auth.organization_audit.get(),
        reads_pending_invitations: p.reads_auth.pending_invitations.get(),
        reads_sessions: p.reads_auth.sessions.get(),
        reads_subscriptions: p.reads_auth.subscriptions.get(),
        reads_plans: p.reads_auth.plans.get(),
        reads_credits: p.reads_auth.credits.get(),
        reads_invoices: p.reads_auth.invoices.get(),
        reads_passkeys: p.reads_auth.passkeys.get(),
        render: p.render,
        ops,
        css,
        refs: p.refs,
        slots: p.slots,
        slot_uses: p.slot_uses,
    })
}

fn mail_ops(ops: &[Op]) -> bool {
    ops.iter().all(|op| match op {
        Op::Html(s) => !matches!(
            s.split_ascii_whitespace()
                .next()
                .unwrap_or("")
                .to_ascii_lowercase()
                .as_str(),
            "<script" | "<iframe" | "<form" | "<object" | "<embed" | "<base" | "<meta" | "<link"
        ),
        Op::Print(_)
        | Op::Attr(..)
        | Op::Let(..)
        | Op::DefaultProp(..)
        | Op::Head(_)
        | Op::RowKey => true,
        Op::If(_, a, b)
        | Op::Each {
            body: a, empty: b, ..
        } => mail_ops(a) && mail_ops(b),
        _ => false,
    })
}

#[derive(Default)]
struct AuthReads {
    any: Cell<bool>,
    organizations: Cell<Option<bool>>,
    organization_audit: Cell<bool>,
    pending_invitations: Cell<bool>,
    sessions: Cell<bool>,
    subscriptions: Cell<bool>,
    plans: Cell<bool>,
    credits: Cell<bool>,
    invoices: Cell<bool>,
    passkeys: Cell<bool>,
}

struct Children<'a> {
    component: &'a str,
    slots: Vec<(String, Vec<Op>)>,
}

enum RequestKind {
    WebSocket,
    Events,
    Resource,
    Server,
    Http(String),
}

struct Parser<'s> {
    reads_auth: AuthReads,
    http_actions: BTreeSet<String>,
    auth_actions: BTreeSet<String>,
    uploads: BTreeSet<String>,
    render: Option<zidren_runtime::RenderMode>,
    file: &'s str,
    src: &'s str,
    pos: usize,
    keyed_lists: usize,
    loop_bindings: Option<Vec<LoopBinding<'s>>>,
    sig: &'s Signatures,
    scope: String,
    known: BTreeSet<String>,
    mutable: BTreeSet<String>,
    requests: BTreeMap<String, RequestKind>,
    http_calls: usize,
    types: contracts::Types<'s>,
    handlers: BTreeMap<String, Bindings>,
    props: Signature,
    refs: BTreeSet<String>,
    slots: BTreeSet<String>,
    slot_uses: Vec<SlotUse>,
}
impl<'s> Parser<'s> {
    fn new(file: &'s str, src: &'s str, sig: &'s Signatures, scope: String) -> Self {
        Self {
            reads_auth: AuthReads::default(),
            http_actions: BTreeSet::new(),
            auth_actions: BTreeSet::new(),
            uploads: BTreeSet::new(),
            render: None,
            file,
            src,
            pos: 0,
            keyed_lists: 0,
            loop_bindings: None,
            sig,
            scope,
            known: BTreeSet::new(),
            mutable: BTreeSet::new(),
            requests: BTreeMap::new(),
            http_calls: 0,
            types: contracts::Types::default(),
            handlers: BTreeMap::new(),
            props: Signature::new(),
            refs: BTreeSet::new(),
            slots: BTreeSet::new(),
            slot_uses: Vec::new(),
        }
    }
    fn rest(&self) -> &'s str {
        &self.src[self.pos..]
    }
    fn take(&mut self, s: &str) -> bool {
        if self.rest().starts_with(s) {
            self.pos += s.len();
            true
        } else {
            false
        }
    }
    fn skip(&mut self) {
        self.pos = self.src.len() - self.rest().trim_start().len()
    }
    fn error(&self, e: impl std::fmt::Display) -> anyhow::Error {
        diagnostic(self.file, self.src, self.pos, e.to_string())
    }
    fn until(&mut self, stop: &str) -> Result<&'s str> {
        let Some((before, _)) = self.rest().split_once(stop) else {
            return Err(self.error(format!("Expected {stop}")));
        };
        self.pos += before.len() + stop.len();
        Ok(before)
    }
    fn script(&mut self) -> Result<Vec<Op>> {
        let mut ops = vec![];
        self.skip();
        if !self.take("<script>") {
            return Ok(ops);
        }
        loop {
            self.skip();
            if self.take("</script>") {
                break;
            }
            if self.rest().is_empty() {
                return Err(self.error("Missing </script>"));
            }
            if self.take("fn ") {
                let name = self.until("(")?.trim();
                if !expression::ident(name)
                    || self.handlers.contains_key(name)
                    || self.known.contains(name)
                {
                    return Err(self.error(format!("Invalid or duplicate function '{name}'")));
                }
                if !self.take(")") {
                    return Err(self.error("Event functions take no arguments"));
                }
                self.skip();
                if !self.take("{") {
                    return Err(self.error("Expected function body"));
                }
                let statements = self.braced()?;
                let body = self.assignments(statements)?;
                self.handlers.insert(name.into(), body);
                continue;
            }
            let line = resource::statement(self.rest().split("</script>").next().unwrap());
            let stmt = line.trim().trim_end_matches(';');
            if let Some(decl) = stmt.strip_prefix("prop ") {
                let decl = decl.trim_start();
                let mutable = decl.starts_with("mut ");
                let decl = decl.strip_prefix("mut ").unwrap_or(decl);
                let (name, default) = match decl.split_once('=') {
                    Some((name, value)) => (name.trim(), Some(value.trim())),
                    None => (decl.trim(), None),
                };
                if default == Some("") {
                    return Err(self.error(format!("Expected a default value for prop '{name}'")));
                }
                let initial = default.map(|value| self.expr(value)).transpose()?;
                self.bind(name)?;
                if mutable {
                    self.mutable.insert(name.into());
                    ops.push(Op::MutableProp(name.into(), initial));
                } else if let Some(expr) = initial {
                    ops.push(Op::DefaultProp(name.into(), expr));
                }
                self.props.insert(
                    name.into(),
                    PropSpec {
                        mutable,
                        default: default.map(str::to_owned),
                    },
                );
            } else if let Some((hook, end)) = stmt.split_once('(')
                && matches!(hook, "on_mount" | "on_destroy" | "effect")
            {
                let name = end
                    .strip_suffix(')')
                    .ok_or_else(|| self.error("Expected hook(handler)"))?
                    .trim();
                let body = self
                    .handlers
                    .get(name)
                    .ok_or_else(|| self.error(format!("Unknown hook function '{name}'")))?;
                ops.push(Op::Hook(hook.into(), body.clone()));
            } else if let Some((key, val)) =
                stmt.strip_prefix("let ").and_then(|v| v.split_once('='))
            {
                let key = key.trim();
                let mutable = key.starts_with("mut ");
                let key = key.strip_prefix("mut ").unwrap_or(key).trim();
                let value = val.trim();
                if let Some((kind, args)) = value.split_once('(')
                    && matches!(
                        kind,
                        "store" | "context" | "resource" | "server" | "http" | "websocket" | "sse"
                    )
                {
                    if kind == "http" {
                        if mutable {
                            return Err(self.error("Declare an HTTP client with let"));
                        }
                        let (base, method) = http::client(value).map_err(|e| self.error(e))?;
                        ops.push(Op::Http(key.into()));
                        if let Some(method) = method {
                            if !method.starts_with("get(") {
                                return Err(self
                                    .error("Only GET can run on mount. Put writes in a handler"));
                            }
                            let call = self.http_call(&base, method).map_err(|e| self.error(e))?;
                            ops.push(Op::Hook("on_mount".into(), vec![(key.into(), call)]));
                        }
                        self.bind(key)?;
                        self.requests.insert(key.into(), RequestKind::Http(base));
                        self.pos += line.len();
                        continue;
                    }
                    let args = args
                        .strip_suffix(')')
                        .ok_or_else(|| self.error("Missing closing parenthesis"))?;
                    if kind == "resource" {
                        if mutable {
                            return Err(self.error("Declare a resource with let"));
                        }
                        let (op, poll) = self.resource(key, args)?;
                        self.bind(key)?;
                        self.requests.insert(key.into(), RequestKind::Resource);
                        ops.push(op);
                        if let Some(interval) = poll {
                            ops.push(Op::Poll(key.into(), interval));
                        }
                        self.pos += line.len();
                        continue;
                    }
                    let (first, rest) = args
                        .split_once(',')
                        .map_or((args, None), |(a, b)| (a, Some(b.trim())));
                    let Expr::Lit(Value::Text(path)) = self.expr(first.trim())? else {
                        return Err(self.error("Expected a literal name or local API path"));
                    };
                    if kind == "store" || kind == "context" {
                        if !mutable || !expression::ident(&path) {
                            return Err(
                                self.error("Use let mut and an identifier as the shared name")
                            );
                        }
                        let initial = rest.map(|s| self.expr(s)).transpose()?;
                        self.bind(key)?;
                        self.mutable.insert(key.into());
                        if let Some(value) = &initial {
                            self.types.declare(key, value);
                        }
                        ops.push(Op::Shared(key.into(), path, kind == "context", initial));
                    } else {
                        if mutable
                            || !zidren_runtime::local_path(&path)
                            || path.starts_with("/_zidren/")
                        {
                            return Err(self.error("Use let with a local application API path"));
                        }
                        if rest.is_some() || path.contains(['{', '}']) {
                            return Err(
                                self.error(format!("Use {kind} with a fixed path and no options"))
                            );
                        }
                        self.bind(key)?;
                        if kind == "websocket" || kind == "sse" {
                            let socket = kind == "websocket";
                            self.requests.insert(
                                key.into(),
                                if socket {
                                    RequestKind::WebSocket
                                } else {
                                    RequestKind::Events
                                },
                            );
                            ops.push(Op::Live(key.into(), path, socket));
                            self.pos += line.len();
                            continue;
                        }
                        self.types
                            .server(key, &path)
                            .map_err(|message| self.error(message))?;
                        self.requests.insert(key.into(), RequestKind::Server);
                        ops.push(Op::Resource(key.into(), path, true, 0));
                    }
                    self.pos += line.len();
                    continue;
                }
                let value = value
                    .strip_prefix("derived(")
                    .and_then(|v| v.strip_suffix(')'))
                    .unwrap_or(value);
                let expr = self.expr(value)?;
                self.bind(key)?;
                self.types.declare(key, &expr);
                if mutable {
                    self.mutable.insert(key.into());
                    ops.push(Op::State(key.into(), expr));
                } else {
                    ops.push(Op::Let(key.into(), expr));
                }
            } else if !stmt.starts_with("//") {
                return Err(self.error("Expected 'prop name' or 'let name = expression'"));
            }
            self.pos += line.len();
        }
        Ok(ops)
    }
    fn assignments(&mut self, source: &str) -> Result<Bindings> {
        let mut body = vec![];
        for line in source
            .split(http::statements())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            if line.starts_with("http(") {
                let (base, method) =
                    http::client(line).map_err(|e| self.at_source(line, e.to_string()))?;
                let method = method.ok_or_else(|| self.error("Expected an HTTP method"))?;
                let call = self
                    .http_call(&base, method)
                    .map_err(|e| self.at_source(line, e.to_string()))?;
                body.push((format!("$http{}", self.http_calls), call));
                self.http_calls += 1;
                continue;
            }
            if let Some((target, method)) = line.split_once('.')
                && let Some(kind) = self.requests.get(target)
            {
                if let RequestKind::Http(base) = kind {
                    let call = self
                        .http_call(base, method)
                        .map_err(|e| self.at_source(line, e.to_string()))?;
                    body.push((target.into(), call));
                    continue;
                }
                if matches!(kind, RequestKind::Events) {
                    return Err(self.error("SSE is read-only"));
                }
                if matches!(kind, RequestKind::WebSocket) {
                    let value = method
                        .strip_prefix("send(")
                        .and_then(|s| s.strip_suffix(')'))
                        .ok_or_else(|| self.error("Expected .send(message)"))?;
                    let expr = self.expr(value.trim())?;
                    body.push((
                        target.into(),
                        Expr::Invoke("send".into(), vec![("message".into(), expr)]),
                    ));
                    continue;
                }
                let mut args = vec![];
                let operation = if matches!(kind, RequestKind::Server) {
                    let fields = method
                        .strip_prefix("call(")
                        .and_then(|s| s.strip_suffix(')'))
                        .ok_or_else(|| self.error("Expected .call(field, ...)"))?;
                    if !fields.trim().is_empty() {
                        let mut seen = BTreeSet::new();
                        for key in fields.split(',').map(str::trim) {
                            if !expression::ident(key)
                                || !self.known.contains(key)
                                || !seen.insert(key)
                            {
                                return Err(
                                    self.error("Pass distinct local binding names to .call()")
                                );
                            }
                            args.push((key.into(), Expr::Var(key.into())));
                        }
                    }
                    if let Err(message) = self.types.check_call(target, &args) {
                        return Err(self.at_source(line, message));
                    }
                    "call"
                } else {
                    match method {
                        "refresh()" => "refresh",
                        "invalidate()" => "invalidate",
                        "load()" => "load",
                        _ => {
                            return Err(self.error("Expected .load(), .refresh() or .invalidate()"));
                        }
                    }
                };
                body.push((target.into(), Expr::Invoke(operation.into(), args)));
                continue;
            }
            if let Some((target, method)) = line.split_once('.')
                && self.mutable.contains(target)
                && ["push(", "remove(", "reverse(", "clear("]
                    .iter()
                    .any(|prefix| method.starts_with(prefix))
            {
                let expr = self.expr(line)?;
                if !matches!(&expr, Expr::TextMethod("push" | "remove" | "reverse" | "clear", receiver, _) if matches!(receiver.as_ref(), Expr::Var(name) if name == target))
                {
                    return Err(self.error("Expected a single list mutation"));
                }
                body.push((target.to_owned(), expr));
                continue;
            }
            let Some((lhs, rhs)) = line.split_once('=') else {
                return Err(self.error("Expected state assignment"));
            };
            let lhs = lhs.trim();
            let key = lhs.trim_end_matches(['+', '-', '*', '/', '%']).trim();
            if !self.mutable.contains(key) {
                return Err(self.error(format!("'{key}' requires let mut")));
            }
            let op = lhs[key.len()..].trim();
            if op.is_empty()
                && !self.known.contains("event")
                && matches!(rhs.trim(), "event.client_x" | "event.client_y")
            {
                body.push((key.into(), Expr::Var(format!("${}", rhs.trim()))));
                continue;
            }
            let mut value = self.expr(rhs)?;
            if !op.is_empty() {
                if op.len() != 1 {
                    return Err(self.error("Unsupported assignment"));
                }
                value = Expr::Bin(op.into(), Box::new(Expr::Var(key.into())), Box::new(value));
            }
            body.push((key.into(), value));
        }
        if body.is_empty() {
            return Err(self.error("Empty event handler"));
        }
        Ok(body)
    }
    fn bind(&mut self, key: &str) -> Result<()> {
        if !expression::ident(key)
            || self.handlers.contains_key(key)
            || key == "params"
            || !self.known.insert(key.into())
        {
            return Err(self.error(format!("Invalid or duplicate binding '{key}'")));
        }
        Ok(())
    }
    fn expr(&self, s: &str) -> Result<Expr> {
        let expr = expression::parse(s.trim(), &self.known, &self.reads_auth, false)
            .map_err(|e| self.error(e))?;
        if self.types.has_requests() {
            self.types
                .infer(&expr)
                .map_err(|message| self.at_source(s.trim(), message))?;
        }
        Ok(expr)
    }

    // Expressions and handler statements borrow the original source. Use their
    // byte offset even when braced() already advanced beyond a multiline body.
    fn at_source(&self, piece: &str, message: String) -> anyhow::Error {
        let offset = (piece.as_ptr() as usize).wrapping_sub(self.src.as_ptr() as usize);
        diagnostic(
            self.file,
            self.src,
            if offset < self.src.len() {
                offset
            } else {
                self.pos
            },
            message,
        )
    }
    fn braced(&mut self) -> Result<&'s str> {
        let mut quoted = false;
        let mut escaped = false;
        let mut depth = 0;
        for (i, c) in self.rest().char_indices() {
            if escaped {
                escaped = false;
                continue;
            }
            match c {
                '\\' if quoted => escaped = true,
                '"' => quoted = !quoted,
                '{' if !quoted => depth += 1,
                '}' if !quoted && depth > 0 => depth -= 1,
                '}' if !quoted => {
                    let s = &self.rest()[..i];
                    self.pos += i + 1;
                    return Ok(s);
                }
                _ => (),
            }
        }
        Err(self.error("Expected '}'"))
    }
    // A row can start with a component, a conditional or several sibling tags.
    // Mark only elements at the root of a template or keyed loop.
    fn nodes(&mut self, depth: usize, root: bool) -> Result<Vec<Op>> {
        self.children(depth, root, None)
    }
    fn children(
        &mut self,
        depth: usize,
        root: bool,
        mut parent: Option<&mut Children<'_>>,
    ) -> Result<Vec<Op>> {
        if depth > 96 {
            return Err(self.error("Template too deeply nested"));
        }
        let mut out = vec![];
        while !self.rest().is_empty() {
            if ["</", "{/", "{:", "<style>"]
                .iter()
                .any(|stop| self.rest().starts_with(stop))
            {
                break;
            }
            if self.take("<!--") {
                self.until("-->")?;
            } else if self.take("<") {
                self.element(&mut out, depth, root, parent.as_deref_mut())?;
            } else if self.take("{") {
                let start = self.pos;
                let raw = self.braced()?;
                let parse = |p: &mut Self, s: &str| {
                    let end = p.pos;
                    p.pos = start;
                    let result = p.expr(s);
                    p.pos = end;
                    result
                };
                if raw == "#boundary" {
                    let body = self.nodes(depth + 1, root)?;
                    if !self.take("{:catch}") {
                        return Err(self.error("Expected {:catch} in {#boundary}"));
                    }
                    let fallback = self.nodes(depth + 1, root)?;
                    if !self.take("{/boundary}") {
                        return Err(self.error("Expected {/boundary}"));
                    }
                    out.push(Op::Boundary(body, fallback));
                } else if let Some(test) = raw.strip_prefix("#if ") {
                    let cond = parse(self, test)?;
                    out.push(self.conditional(cond, depth, root)?);
                } else if let Some(name) = raw.strip_prefix("#await ") {
                    let name = name.trim();
                    if !matches!(
                        self.requests.get(name),
                        Some(RequestKind::Http(_) | RequestKind::Server | RequestKind::Resource)
                    ) {
                        return Err(
                            self.error("Expected a resource, server or HTTP binding in {#await}")
                        );
                    }
                    out.push(self.await_branch(name, "pending", depth, root)?);
                    if !self.take("{:then") {
                        return Err(self.error("Expected {:then value} in {#await}"));
                    }
                    out.push(self.await_branch(name, "then", depth, root)?);
                    if self.take("{:catch") {
                        out.push(self.await_branch(name, "catch", depth, root)?);
                    }
                    if !self.take("{/await}") {
                        return Err(self.error("Expected {/await}"));
                    }
                } else if let Some(s) = raw.strip_prefix("#each ") {
                    // Skip separators inside quoted strings in the list or key.
                    let Some((list, binding)) = each_binding(s) else {
                        return Err(self.error("Expected {#each list as item}"));
                    };
                    let list = parse(self, list)?;
                    let (bindings, key) = match binding.trim().split_once('(') {
                        Some((name, tail)) => {
                            let key = tail
                                .strip_suffix(')')
                                .filter(|s| !s.trim().is_empty())
                                .ok_or_else(|| {
                                    self.error("Expected {#each list as item (item.id)}")
                                })?;
                            (name.trim(), Some(key))
                        }
                        None => (binding.trim(), None),
                    };
                    let (name, index) = match bindings.split_once(',') {
                        Some((name, index)) => (name.trim(), Some(index.trim())),
                        None => (bindings, None),
                    };
                    self.bind(name)?;
                    self.types
                        .each(name, &list)
                        .map_err(|message| self.error(message))?;
                    if let Some(index) = index {
                        self.bind(index)?;
                        self.types.index(index);
                    }
                    let mut declarations = 0..0;
                    if let Some(locals) = &mut self.loop_bindings {
                        let start = self.pos - 1 - binding.trim_start().len();
                        let first = locals.len();
                        locals.push(LoopBinding {
                            name,
                            start,
                            is_index: false,
                            await_branch: None,
                            end: self.src.len() + 1,
                        });
                        if let Some(index) = index {
                            locals.push(LoopBinding {
                                name: index,
                                start: start + bindings.len() - index.len(),
                                is_index: true,
                                await_branch: None,
                                end: self.src.len() + 1,
                            });
                        }
                        declarations = first..locals.len();
                    }
                    let key = if let Some(key) = key {
                        self.keyed_lists += 1;
                        Some((self.keyed_lists, parse(self, key)?))
                    } else {
                        None
                    };
                    let body = self.nodes(depth + 1, root || key.is_some())?;
                    if let Some(locals) = &mut self.loop_bindings {
                        for local in &mut locals[declarations] {
                            local.end = self.pos;
                        }
                    }
                    self.known.remove(name);
                    self.types.remove(name);
                    if let Some(index) = index {
                        self.known.remove(index);
                        self.types.remove(index);
                    }
                    let empty = if self.take("{:else}") {
                        self.nodes(depth + 1, root)?
                    } else {
                        vec![]
                    };
                    if !self.take("{/each}") {
                        return Err(self.error("Expected {/each}"));
                    }
                    out.push(Op::Each {
                        list,
                        name: name.into(),
                        index: index.map(str::to_owned),
                        key,
                        body,
                        empty,
                    });
                } else {
                    out.push(Op::Print(parse(self, raw)?))
                }
            } else {
                let n = self.rest().find(['<', '{']).unwrap_or(self.rest().len());
                out.push(Op::Html(self.rest()[..n].to_string()));
                self.pos += n;
            }
        }
        Ok(out)
    }
    // A branch is a zero-or-one row list. Reuse scoped list templates so
    // expressions and handlers only run while the branch is mounted.
    fn await_branch(
        &mut self,
        request: &str,
        branch: &'static str,
        depth: usize,
        root: bool,
    ) -> Result<Op> {
        let mut declaration = None;
        let mut name = "$await";
        if branch != "pending" {
            let start = self.pos;
            let raw = self.braced()?;
            if !raw.is_empty() && !raw.starts_with(char::is_whitespace) {
                return Err(self.error("Expected a space before the await binding"));
            }
            if !raw.trim().is_empty() {
                name = raw.trim();
                self.bind(name)?;
                self.types.awaited(request, branch, name);
                if let Some(locals) = &mut self.loop_bindings {
                    declaration = Some(locals.len());
                    locals.push(LoopBinding {
                        name,
                        start: start + raw.len() - raw.trim_start().len(),
                        is_index: false,
                        await_branch: Some(branch),
                        end: self.src.len() + 1,
                    });
                }
            }
        }
        let body = self.nodes(depth + 1, root)?;
        if let Some(index) = declaration {
            self.loop_bindings.as_mut().unwrap()[index].end = self.pos;
        }
        self.known.remove(name);
        self.types.remove(name);
        Ok(Op::Each {
            list: Expr::Await(Box::new(Expr::Var(request.into())), branch),
            name: name.into(),
            index: None,
            key: None,
            body,
            empty: vec![],
        })
    }

    fn conditional(&mut self, test: Expr, depth: usize, root: bool) -> Result<Op> {
        let yes = self.nodes(depth + 1, root)?;
        let mut branches = Vec::new();
        while self.take("{:else if") {
            let start = self.pos;
            let raw = self.braced()?;
            if !raw.starts_with(char::is_whitespace) || raw.trim().is_empty() {
                self.pos = start;
                return Err(self.error("Expected a condition in {:else if ...}"));
            }
            let end = self.pos;
            self.pos = start + raw.len() - raw.trim_start().len();
            let condition = self.expr(raw)?;
            self.pos = end;
            // Each branch lowers to another if inside the preceding else.
            let body = self.nodes(depth + 2 + branches.len(), root)?;
            branches.push((condition, body));
        }
        let mut no = if self.take("{:else}") {
            let body = self.nodes(depth + 1 + branches.len(), root)?;
            if self.rest().starts_with("{:else") {
                return Err(self.error("The {:else} branch must be last"));
            }
            body
        } else {
            vec![]
        };
        if !self.take("{/if}") {
            return Err(self.error("Expected {/if}"));
        }
        for (condition, body) in branches.into_iter().rev() {
            no = vec![Op::If(condition, body, no)];
        }
        Ok(Op::If(test, yes, no))
    }

    fn name(&mut self) -> Result<&'s str> {
        let s = self.rest();
        let n = s
            .bytes()
            .take_while(|c| c.is_ascii_alphanumeric() || b"-_:".contains(c))
            .count();
        if n == 0 || !s.as_bytes()[0].is_ascii_alphabetic() {
            return Err(self.error("Expected a tag or attribute name"));
        }
        self.pos += n;
        Ok(&s[..n])
    }
    fn value(&mut self) -> Result<Expr> {
        if self.take("{") {
            let raw = self.braced()?;
            return self.expr(raw);
        }
        let quote = if self.take("\"") {
            "\""
        } else if self.take("'") {
            "'"
        } else {
            return Err(self.error("Expected quoted value or {expression}"));
        };
        let raw = self.until(quote)?;
        let mut expr = Expr::Lit(Value::Text(String::new()));
        let mut rest = raw;
        while let Some((prefix, after)) = rest.split_once('{') {
            let Some((code, suffix)) = after.split_once('}') else {
                return Err(self.error("Unclosed interpolation in attribute"));
            };
            expr = concat(expr, Expr::Lit(Value::Text(prefix.into())));
            expr = concat(expr, self.expr(code)?);
            rest = suffix;
        }
        if raw == rest {
            return Ok(Expr::Lit(Value::Text(raw.into())));
        }
        Ok(concat(expr, Expr::Lit(Value::Text(rest.into()))))
    }
    fn external_script(&mut self, depth: usize) -> Result<Op> {
        if depth != 0 || !std::path::Path::new(self.file).ends_with("layout.zidren") {
            return Err(self.error(
                "Use a leading <script> block or a top-level external script in layout.zidren",
            ));
        }
        let mut src = None;
        let mut kind = None;
        let mut defer = false;
        let mut seen = BTreeSet::new();
        loop {
            self.skip();
            if self.take(">") {
                break;
            }
            let key = self.name()?.to_ascii_lowercase();
            if !seen.insert(key.clone()) {
                return Err(self.error(format!("Duplicate script attribute '{key}'")));
            }
            self.skip();
            if key == "defer" && !self.rest().starts_with('=') {
                defer = true;
                continue;
            }
            if !self.take("=") {
                return Err(self.error("Expected a literal script attribute"));
            }
            self.skip();
            let Expr::Lit(Value::Text(value)) = self.value()? else {
                return Err(self.error("Script attributes must be static strings"));
            };
            match key.as_str() {
                "src" if zidren_runtime::local_path(&value) => src = Some(value),
                "src" => return Err(self.error("Use a local script path such as /site.js")),
                "type" => kind = Some(value),
                "defer" if value.is_empty() || value.eq_ignore_ascii_case("defer") => defer = true,
                _ => return Err(self.error("External scripts accept only src, type and defer")),
            }
        }
        let src = src.ok_or_else(|| self.error("External script requires src"))?;
        self.skip();
        if !self.take("</") || !self.name()?.eq_ignore_ascii_case("script") {
            return Err(self.error("Expected </script> without inline content"));
        }
        self.skip();
        if !self.take(">") {
            return Err(self.error("Expected </script>"));
        }
        Ok(Op::Script(src, kind, defer))
    }
    fn slot_name(&mut self) -> Result<(String, usize)> {
        self.skip();
        if !self.take("=") {
            return Err(self.error("Expected a quoted slot name"));
        }
        self.skip();
        let quote = if self.take("\"") {
            "\""
        } else if self.take("'") {
            "'"
        } else {
            return Err(self.error("Use a static quoted slot name"));
        };
        let offset = self.pos;
        let name = self.until(quote)?;
        if !name.starts_with(|c: char| c.is_ascii_alphabetic())
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
            || name == "default"
        {
            return Err(
                self.error("Use a name like 'actions' or omit the name for the default slot")
            );
        }
        Ok((name.into(), offset))
    }
    fn element(
        &mut self,
        out: &mut Vec<Op>,
        depth: usize,
        root: bool,
        parent: Option<&mut Children<'_>>,
    ) -> Result<()> {
        let tag = self.name()?;
        if tag == "slot" {
            self.skip();
            let mut name = String::new();
            if self.take("name") {
                (name, _) = self.slot_name()?;
                self.slots.insert(name.clone());
                self.skip();
            }
            let fallback = if self.take("/>") {
                vec![]
            } else if self.take(">") {
                let body = self.nodes(depth + 1, root)?;
                if !self.take("</slot>") {
                    return Err(self.error("Expected </slot>"));
                }
                body
            } else {
                return Err(self.error("Use <slot /> or <slot name=\"actions\" />"));
            };
            out.push(Op::Slot(name, fallback));
            return Ok(());
        }
        if tag == "zidren:options" {
            if depth != 0
                || !std::path::Path::new(self.file).ends_with("page.zidren")
                || self.render.is_some()
            {
                return Err(self.error("Use a single top-level <zidren:options /> in page.zidren"));
            }
            self.skip();
            if !self.take("render") {
                return Err(self.error("Expected render"));
            }
            self.skip();
            if !self.take("=") {
                return Err(self.error("Expected render mode"));
            }
            self.skip();
            let Expr::Lit(Value::Text(mode)) = self.value()? else {
                return Err(self.error("Use a static render mode"));
            };
            self.render = Some(mode.parse().map_err(|e| self.error(e))?);
            self.skip();
            if !self.take("/>") {
                return Err(self.error("Expected /> after render mode"));
            }
            return Ok(());
        }
        if matches!(tag, "zidren:head" | "zidren:mail") {
            let file = std::path::Path::new(self.file);
            let mail = tag == "zidren:mail";
            let allowed = if file.parent().is_some_and(|p| p.ends_with("app/emails")) {
                mail
            } else {
                !mail
                    && ["page.zidren", "404.zidren", "500.zidren"]
                        .iter()
                        .any(|name| file.ends_with(name))
            };
            if depth != 0 || !allowed || out.iter().any(|op| matches!(op, Op::Head(_))) {
                return Err(self.error(if mail {
                    "Use a single top-level <zidren:mail /> in app/emails"
                } else {
                    "Use a single top-level <zidren:head /> in a page"
                }));
            }
            let mut fields = Bindings::new();
            loop {
                self.skip();
                if self.take("/>") {
                    break;
                }
                let key = self.name()?;
                let key = match (mail, key) {
                    (true, "subject") => "title",
                    (true, "text") => "description",
                    (
                        false,
                        "title" | "description" | "markdown" | "canonical" | "image" | "type",
                    ) => key,
                    _ => return Err(self.error(format!("Unknown metadata field '{key}'"))),
                };
                if fields.iter().any(|(field, _)| field == key) {
                    return Err(self.error(format!("Unknown or duplicate metadata field '{key}'")));
                }
                self.skip();
                if !self.take("=") {
                    return Err(self.error("Expected a metadata value"));
                }
                self.skip();
                let value = self.value()?;
                if matches!(key, "canonical" | "image")
                    && let Expr::Lit(Value::Text(path)) = &value
                    && !zidren_runtime::seo_url(path)
                {
                    return Err(self.error(format!("Expected a local or HTTP(S) URL for {key}")));
                }
                if key == "markdown"
                    && let Expr::Lit(Value::Text(path)) = &value
                    && !zidren_runtime::local_path(path)
                {
                    return Err(self.error("Use a local Markdown URL such as /docs/page.md"));
                }
                fields.push((key.to_owned(), value));
            }
            if mail && !fields.iter().any(|(key, _)| key == "title") {
                return Err(self.error("Missing email subject"));
            }
            out.push(Op::Head(fields));
            return Ok(());
        }
        if tag.eq_ignore_ascii_case("script") {
            out.push(self.external_script(depth)?);
            return Ok(());
        }
        let component = tag.as_bytes()[0].is_ascii_uppercase();
        let fragment = tag == "zidren:fragment";
        if fragment && parent.is_none() {
            return Err(
                self.error("Place <zidren:fragment slot=\"...\"> directly inside a component")
            );
        }
        let mut destination = None;
        if tag.eq_ignore_ascii_case("style") {
            return Err(self.error("Place <script> first and <style> last"));
        }
        if component && !self.sig.contains_key(tag) {
            return Err(self.error(format!("Unknown component <{tag}>")));
        }
        let mut attrs = Bindings::new();
        let mut props = Vec::new();
        let mut group = None;
        let mut classes = Bindings::new();
        let mut events = vec![];
        let mut seen = BTreeSet::new();
        let closed = loop {
            self.skip();
            if self.take("/>") {
                break true;
            }
            if self.take(">") {
                break false;
            }
            let shorthand = self.take("{");
            if shorthand {
                self.skip();
            }
            let start = self.pos;
            let mut key = self.name()?;
            if !component && !shorthand && key.starts_with("on") {
                while self.take("|") {
                    self.name()?;
                }
                key = &self.src[start..self.pos];
            }
            // HTML-style names still need an explicitly declared prop.
            if component
                && !shorthand
                && (key.contains('-') || matches!(key, "type" | "for" | "as" | "loop" | "async"))
                && let Some((declared, _)) = self.sig[tag].get_key_value(&if key.contains('-') {
                    key.replace('-', "_")
                } else {
                    format!("{key}_")
                })
            {
                key = declared;
            }
            if key == "slot"
                && !shorthand
                && parent.is_some()
                && !(component && self.sig[tag].contains_key("slot"))
            {
                if destination.is_some() {
                    return Err(self.error("Duplicate slot attribute"));
                }
                destination = Some(self.slot_name()?);
                continue;
            }
            if fragment {
                return Err(self.error("A <zidren:fragment> accepts only a slot attribute"));
            }
            if shorthand {
                self.skip();
                if !self.take("}") || !expression::ident(key) {
                    return Err(self.error("Expected a single binding in attribute shorthand"));
                }
            }
            if !component && key.to_ascii_lowercase().starts_with("data-zidren-") {
                return Err(
                    self.error("The data-zidren- prefix is reserved for generated attributes")
                );
            }
            let binding = key.strip_prefix("bind:");
            let name = if component {
                binding.unwrap_or(key)
            } else {
                key
            };
            if !seen.insert(name.to_string()) {
                return Err(self.error(format!("Duplicate attribute '{name}'")));
            }
            if !component && key == "copy:target" {
                self.skip();
                if tag != "button" || !self.take("=") {
                    return Err(self.error("Use copy:target on a button with a target ID"));
                }
                self.skip();
                let Expr::Lit(Value::Text(id)) = self.value()? else {
                    return Err(self.error("Expected a static target ID"));
                };
                if id.is_empty() || id.contains(char::is_whitespace) {
                    return Err(self.error("Expected a nonempty ID without whitespace"));
                }
                events.push(Op::CopyTarget(id));
                continue;
            }
            if !component && key == "focus:group" {
                self.skip();
                if !self.take("=") {
                    return Err(self.error("Expected a focus group name"));
                }
                self.skip();
                let Expr::Lit(Value::Text(group)) = self.value()? else {
                    return Err(self.error("Expected a static focus group name"));
                };
                if !matches!(group.as_str(), "tabs" | "accordion" | "listbox") {
                    return Err(self.error("Expected tabs, accordion or listbox for focus:group"));
                }
                events.push(Op::FocusGroup(group));
                continue;
            }
            if let Some(attr) = binding {
                self.skip();
                let target = if self.take("=") {
                    self.skip();
                    if !self.take("{") {
                        return Err(self.error("Expected a mutable binding in braces"));
                    }
                    self.braced()?.trim()
                } else {
                    attr
                };
                if !self.mutable.contains(target) {
                    return Err(self.error(format!(
                        "bind:{attr} requires a let mut or prop mut binding, got '{target}'"
                    )));
                }
                if component {
                    match self.sig[tag].get(attr) {
                        Some(spec) if spec.mutable => {
                            props.push((attr.into(), Prop::Bind(target.into())))
                        }
                        Some(_) => {
                            return Err(self.error(format!(
                                "Declare 'prop mut {attr}' in <{tag}> to use bind:{attr}"
                            )));
                        }
                        None => return Err(self.error(format!("Unknown prop '{attr}' on <{tag}>"))),
                    }
                } else if tag == "input" && attr == "group" {
                    group = Some(target);
                } else if matches!(
                    (tag, attr),
                    ("input", "value" | "checked" | "indeterminate")
                        | ("select" | "textarea", "value")
                        | ("details", "open")
                        | ("div", "drag")
                ) {
                    events.insert(0, Op::Bind(attr.into(), target.into()));
                } else {
                    return Err(self.error(format!("Unsupported bind:{attr} on <{tag}>")));
                }
                continue;
            }
            if shorthand {
                attrs.push((key.into(), self.expr(key)?));
                continue;
            }
            self.skip();
            if let Some(name) = key.strip_prefix("class:") {
                if component {
                    return Err(self.error("Use class directives on HTML elements"));
                }
                if name.is_empty() || name.contains(':') {
                    return Err(self.error("Expected class:name={condition}"));
                }
                let condition = if self.take("=") {
                    self.skip();
                    if !self.take("{") {
                        return Err(
                            self.error("Use a boolean expression in class:name={condition}")
                        );
                    }
                    let raw = self.braced()?;
                    self.expr(raw)?
                } else {
                    if !expression::ident(name) || !self.known.contains(name) {
                        return Err(self.error(format!(
                            "Expected a binding named '{name}' or an explicit class condition"
                        )));
                    }
                    Expr::Var(name.into())
                };
                if matches!(
                    condition,
                    Expr::Lit(Value::Text(_) | Value::Num(_)) | Expr::Array(_)
                ) {
                    return Err(
                        self.error(format!("Expected a boolean condition for class:{name}"))
                    );
                }
                classes.push((name.into(), condition));
                continue;
            }
            if !component && let Some(event) = key.strip_prefix("on") {
                if !self.take("=") {
                    return Err(self.error("Expected an event or binding"));
                }
                self.skip();
                if !self.take("{") {
                    return Err(self.error("Use {handler} or {() => state = value}"));
                }
                let action = self.braced()?.trim();
                events::validate(event).map_err(|message| self.error(message))?;
                let body = if let Some(source) = action.strip_prefix("() =>") {
                    self.assignments(source)?
                } else {
                    self.handlers
                        .get(action)
                        .cloned()
                        .ok_or_else(|| self.error(format!("Unknown event function '{action}'")))?
                };
                events.push(Op::Event(event.into(), body));
                continue;
            }
            let value = if self.take("=") {
                self.skip();
                if tag == "form" && key == "action" && self.take("{") {
                    let raw = self.braced()?;
                    expression::parse(raw.trim(), &self.known, &self.reads_auth, true)
                        .map_err(|e| self.error(e))?
                } else {
                    self.value()?
                }
            } else {
                Expr::Lit(Value::Bool(true))
            };
            attrs.push((key.into(), value));
        };
        if tag == "input"
            && seen.contains("bind:indeterminate")
            && !attrs.iter().any(|(k, v)| {
                k.eq_ignore_ascii_case("type")
                    && matches!(v, Expr::Lit(Value::Text(t)) if t.eq_ignore_ascii_case("checkbox"))
            })
        {
            return Err(self.error("bind:indeterminate requires a checkbox"));
        }
        if let Some(key) = group {
            if seen.iter().any(|name| name.eq_ignore_ascii_case("checked"))
                || seen.contains("bind:checked")
                || seen.contains("bind:value")
            {
                return Err(self.error(
                    "bind:group controls checked and cannot be combined with another binding",
                ));
            }
            let mut types = attrs.iter().filter(|(k, _)| k.eq_ignore_ascii_case("type"));
            let multiple = match (types.next(), types.next()) {
                (Some((_, Expr::Lit(Value::Text(t)))), None) if t.eq_ignore_ascii_case("radio") => {
                    false
                }
                (Some((_, Expr::Lit(Value::Text(t)))), None)
                    if t.eq_ignore_ascii_case("checkbox") =>
                {
                    true
                }
                _ => return Err(self.error("bind:group requires a static radio or checkbox type")),
            };
            let Some(i) = attrs
                .iter()
                .position(|(k, _)| k.eq_ignore_ascii_case("value"))
            else {
                return Err(self.error("bind:group requires an explicit value"));
            };
            let (_, option) = attrs.remove(i);
            if attrs.iter().any(|(k, _)| k.eq_ignore_ascii_case("value")) {
                return Err(self.error("Duplicate value on bind:group"));
            }
            events.insert(
                0,
                Op::Group {
                    key: key.into(),
                    option,
                    multiple,
                },
            );
        }
        if !classes.is_empty() {
            // Compile one attribute regardless of where the base class was written.
            let base = if let Some(i) = attrs
                .iter()
                .position(|(key, _)| key.eq_ignore_ascii_case("class"))
            {
                let (_, value) = attrs.remove(i);
                if attrs
                    .iter()
                    .any(|(key, _)| key.eq_ignore_ascii_case("class"))
                {
                    return Err(self.error("Duplicate attribute 'class'"));
                }
                value
            } else {
                Expr::Lit(Value::Text(String::new()))
            };
            attrs.push(("class".into(), Expr::Classes(Box::new(base), classes)));
        }
        if fragment && destination.is_none() {
            return Err(self.error("Expected a slot attribute on <zidren:fragment>"));
        }
        if component {
            let signature = &self.sig[tag];
            for (name, spec) in signature {
                if spec.default.is_none() && !seen.contains(name) {
                    return Err(self.error(format!("Missing required prop '{name}' on <{tag}>")));
                }
            }
            if let Some(name) = seen.iter().find(|name| !signature.contains_key(*name)) {
                return Err(self.error(format!("Unknown prop '{name}' on <{tag}>")));
            }
            self.refs.insert(tag.into());
        }
        let void = matches!(
            tag,
            "area"
                | "base"
                | "br"
                | "col"
                | "embed"
                | "hr"
                | "img"
                | "input"
                | "link"
                | "meta"
                | "param"
                | "source"
                | "track"
                | "wbr"
        );
        let mut children = Children {
            component: tag,
            slots: Vec::new(),
        };
        let body = if closed || void {
            vec![]
        } else {
            let body = self.children(
                depth + 1,
                (component || fragment) && root,
                component.then_some(&mut children),
            )?;
            if !self.take(&format!("</{tag}>")) {
                return Err(self.error(format!("Expected </{tag}>")));
            }
            body
        };
        let start = out.len();
        let mut action_name = None;
        let is_action = |(key, value): &(String, Expr)| {
            key == "action"
                && matches!(value,Expr::Field(root,_) if matches!(root.as_ref(),Expr::Var(id) if id=="actions"))
        };
        if tag == "form"
            && let Some(idx) = attrs.iter().position(is_action)
        {
            if seen.contains("method") {
                return Err(self.error("Zidren action forms already use POST"));
            }
            let (_, Expr::Field(_, name)) = attrs.remove(idx) else {
                unreachable!()
            };
            let builtin = name.starts_with("auth.") || name.starts_with("stripe.");
            let portable = self.types.contracts.is_some_and(|c| c.http_forms)
                && matches!(
                    name.as_str(),
                    "auth.sign_in_email" | "auth.sign_up_email" | "auth.sign_out"
                );
            if portable {
                self.http_actions.insert(name.clone());
            } else if builtin {
                self.auth_actions.insert(name.clone());
            }
            if let Some(i) = attrs.iter().position(|(key, _)| key == "multipart") {
                if !matches!(attrs[i].1, Expr::Lit(Value::Bool(true)))
                    || attrs
                        .iter()
                        .any(|(key, _)| key.eq_ignore_ascii_case("enctype"))
                {
                    return Err(self.error("Use multipart alone on an upload form"));
                }
                attrs[i] = (
                    "enctype".into(),
                    Expr::Lit(Value::Text("multipart/form-data".into())),
                );
            }
            let multipart = attrs.iter().any(|(key, value)| {
                key.eq_ignore_ascii_case("enctype")
                    && matches!(value, Expr::Lit(Value::Text(s)) if s.eq_ignore_ascii_case("multipart/form-data"))
            });
            if multipart {
                if builtin {
                    return Err(self.error("Multipart uploads require a custom server action"));
                }
                self.uploads.insert(name.clone());
            }
            attrs.push(("method".into(), Expr::Lit(Value::Text("post".into()))));
            attrs.push((
                if portable {
                    "data-zidren-account"
                } else {
                    "data-zidren-action"
                }
                .into(),
                Expr::Lit(Value::Text(name.clone())),
            ));
            if !portable {
                action_name = Some(name);
            }
        }
        if component {
            props.extend(attrs.into_iter().map(|(key, value)| {
                let prop = if self.sig[tag][&key].mutable {
                    Prop::Initial(value)
                } else {
                    Prop::Read(value)
                };
                (key, prop)
            }));
            // Indentation between named children does not replace default content.
            if body
                .iter()
                .any(|op| !matches!(op, Op::Html(s) if s.trim().is_empty()))
            {
                children.slots.push((String::new(), body));
            }
            out.push(Op::Component(tag.into(), props, children.slots));
        } else if fragment {
            out.extend(body);
        } else {
            out.push(Op::Html(format!("<{tag} {}", self.scope)));
            if root {
                out.push(Op::RowKey);
            }
            if tag == "option" {
                let explicit = attrs.iter().find(|(k, _)| k.eq_ignore_ascii_case("value"));
                let value = match (explicit, body.as_slice()) {
                    (Some((_, value)), _) | (None, [Op::Print(value)]) => Some(value.clone()),
                    (None, [Op::Html(text)]) => Some(Expr::Lit(Value::Text(
                        text.split_ascii_whitespace().collect::<Vec<_>>().join(" "),
                    ))),
                    (None, []) => Some(Expr::Lit(Value::Text(String::new()))),
                    _ => None,
                };
                if let Some(value) = value {
                    out.push(Op::Selected(value));
                }
            }
            let mut multiple = false;
            if tag == "select"
                && seen.contains("bind:value")
                && let Some((_, value)) = attrs
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case("multiple"))
            {
                multiple = match value {
                    Expr::Lit(Value::Bool(flag)) => *flag,
                    Expr::Lit(Value::Text(_)) => true,
                    _ => return Err(self.error("Use a static multiple attribute with bind:value")),
                };
            }
            for (key, value) in attrs {
                if key.to_ascii_lowercase().starts_with("on") || key.eq_ignore_ascii_case("srcdoc")
                {
                    return Err(self.error(format!("Unsupported attribute '{key}'")));
                }
                out.push(Op::Attr(key, value));
            }
            for event in &events {
                if let Op::Bind(attr, _) = event
                    && seen.contains(attr)
                {
                    return Err(self.error(format!("Duplicate binding for {attr}")));
                }
            }
            let control = if matches!(tag, "select" | "textarea") {
                events
                    .iter()
                    .position(|op| matches!(op, Op::Bind(attr, _) if attr == "value"))
                    .map(|index| events.remove(index))
            } else {
                None
            };
            out.extend(events);
            if let Some(Op::Bind(_, key)) = control {
                if tag == "textarea" {
                    if body
                        .iter()
                        .any(|op| !matches!(op, Op::Html(s) if s.trim().is_empty()))
                    {
                        return Err(
                            self.error("Set the initial textarea content through bind:value")
                        );
                    }
                    out.push(Op::Textarea(key));
                } else {
                    out.push(Op::Select {
                        key,
                        multiple,
                        body,
                    });
                }
            } else {
                out.push(Op::Html(">".into()));
                if let Some(action) = action_name {
                    out.push(Op::Html(format!(r#"<input type="hidden" name="_action" value="{action}"><input type="hidden" name="_csrf" value=""#)));
                    out.push(Op::Print(Expr::Field(
                        Box::new(Expr::Var("form".into())),
                        "csrf".into(),
                    )));
                    out.push(Op::Html("\">".into()));
                    if action.starts_with("stripe.") {
                        out.push(Op::Html(
                            r#"<input type="hidden" name="_attempt" value=""#.into(),
                        ));
                        out.push(Op::Print(Expr::Field(
                            Box::new(Expr::Var("form".into())),
                            "payment_attempt".into(),
                        )));
                        out.push(Op::Html("\">".into()));
                    }
                }
                out.extend(body);
            }
            if !void {
                out.push(Op::Html(format!("</{tag}>")))
            }
        }
        if let (Some(parent), Some((name, offset))) = (parent, destination) {
            if parent.slots.iter().any(|(key, _)| *key == name) {
                return Err(
                    self.error(format!("Duplicate slot '{name}' on <{}>", parent.component))
                );
            }
            self.slot_uses.push(SlotUse {
                component: parent.component.into(),
                name: name.clone(),
                offset,
            });
            parent.slots.push((name, out.split_off(start)));
        }
        Ok(())
    }
}
fn concat(a: Expr, b: Expr) -> Expr {
    Expr::Bin("+".into(), Box::new(a), Box::new(b))
}

fn each_binding(source: &str) -> Option<(&str, &str)> {
    let mut quoted = false;
    let mut chars = source.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' if quoted => {
                chars.next();
            }
            '"' => quoted = !quoted,
            ' ' if !quoted && source[index..].starts_with(" as ") => {
                return Some((&source[..index], &source[index + 4..]));
            }
            _ => {}
        }
    }
    None
}
