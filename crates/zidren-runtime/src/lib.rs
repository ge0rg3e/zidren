mod calendar;
mod client;
mod rows;
mod seo;
pub use seo::{Seo, seo_url};
mod mail;
pub use client::Fragment;
pub const ACCOUNT_JS: &[u8] = include_bytes!("account.js");
pub const HINTS_JS: &str = include_str!("hints.js");
pub const BINDINGS_JS: &str = include_str!("bindings.js");
pub const ISLANDS_JS: &str = include_str!("islands.js");
use client::{Client, Scope};
pub use mail::{MailTemplate, RenderedMail};
use std::collections::{BTreeMap, BTreeSet};

pub type Params = BTreeMap<String, String>;
pub type Templates = BTreeMap<String, Vec<Op>>;
pub type Bindings = Vec<(String, Expr)>;

/// URL form fields, preserving the order of repeated values.
#[derive(Debug, Default)]
pub struct Query(BTreeMap<String, Vec<String>>);

impl Query {
    pub fn parse(raw: &str) -> Self {
        let mut query = Self::default();
        for (key, value) in form_urlencoded::parse(raw.as_bytes()) {
            query
                .0
                .entry(key.into_owned())
                .or_default()
                .push(value.into_owned());
        }
        query
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.all(key).first().map(String::as_str)
    }

    pub fn all(&self, key: &str) -> &[String] {
        self.0.get(key).map(Vec::as_slice).unwrap_or_default()
    }
}

#[derive(Clone, Copy)]
struct Request<'a> {
    messages: Option<&'a BTreeMap<String, String>>,
    params: &'a Params,
    query: &'a Query,
}

#[derive(Debug, Default, PartialEq, Eq, Clone, Copy)]
pub enum RenderMode {
    Server,
    Client,
    #[default]
    Hybrid,
}

impl std::str::FromStr for RenderMode {
    type Err = &'static str;
    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value {
            "server" => Ok(Self::Server),
            "client" => Ok(Self::Client),
            "hybrid" => Ok(Self::Hybrid),
            _ => Err("Expected render mode 'server', 'client' or 'hybrid'"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Num(i64),
    Bool(bool),
    List(Vec<Value>),
    Object(ParamsData),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Await(Box<Expr>, &'static str),
    Invoke(String, Bindings),
    Lit(Value),
    Var(String),
    Param(String),
    Translate(String),
    Query(String, bool),
    Field(Box<Expr>, String),
    Array(Vec<Expr>),
    Classes(Box<Expr>, Bindings),
    TextMethod(&'static str, Box<Expr>, Option<Box<Expr>>),
    Bin(String, Box<Expr>, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

/// How a component receives a prop from its caller.
#[derive(Debug)]
pub enum Prop {
    Read(Expr),
    Initial(Expr),
    Bind(String),
}

#[derive(Debug)]
pub enum Op {
    Shared(String, String, bool, Option<Expr>),
    Resource(String, String, bool, u32),
    Http(String),
    Live(String, String, bool),
    ReactiveResource(String, String, Vec<Expr>, u32, u32),
    Poll(String, u32),
    Hook(String, Bindings),
    Head(Bindings),
    Script(String, Option<String>, bool),
    Html(String),
    Print(Expr),
    Attr(String, Expr),
    Let(String, Expr),
    DefaultProp(String, Expr),
    MutableProp(String, Option<Expr>),
    State(String, Expr),
    CopyTarget(String),
    FocusGroup(String),
    Event(String, Bindings),
    Bind(String, String),
    Textarea(String),
    Select {
        key: String,
        multiple: bool,
        body: Vec<Op>,
    },
    Selected(Expr),
    Group {
        key: String,
        option: Expr,
        multiple: bool,
    },
    /// An empty name selects the default slot.
    Slot(String, Vec<Op>),
    Boundary(Vec<Op>, Vec<Op>),
    If(Expr, Vec<Op>, Vec<Op>),
    Each {
        list: Expr,
        name: String,
        index: Option<String>,
        key: Option<(usize, Expr)>,
        body: Vec<Op>,
        empty: Vec<Op>,
    },
    RowKey,
    Component(String, Vec<(String, Prop)>, Vec<(String, Vec<Op>)>),
}

pub fn local_path(raw: &str) -> bool {
    raw.starts_with('/')
        && !raw.starts_with("//")
        && !raw.contains(['\\', '#'])
        && !raw.chars().any(|c| c.is_control() || c.is_whitespace())
}

pub fn escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

type Result<T> = std::result::Result<T, String>;
pub type ParamsData = BTreeMap<String, Value>;
type Env = ParamsData;

impl TryFrom<serde_json::Value> for Value {
    type Error = String;
    fn try_from(v: serde_json::Value) -> Result<Self> {
        use serde_json::Value as Json;
        Ok(match v {
            Json::Null => Self::Text(String::new()),
            Json::Number(n) => Self::Num(n.as_i64().ok_or("Expected a signed integer")?),
            Json::Bool(b) => Self::Bool(b),
            Json::String(s) => Self::Text(s),
            Json::Array(values) => Self::List(
                values
                    .into_iter()
                    .map(Self::try_from)
                    .collect::<Result<_>>()?,
            ),
            Json::Object(map) => Self::Object(
                map.into_iter()
                    .map(|(k, v)| Ok((k, Self::try_from(v)?)))
                    .collect::<Result<_>>()?,
            ),
        })
    }
}

fn attribute(name: &str, value: Value) -> Result<String> {
    let key = name.to_ascii_lowercase();
    if matches!(
        key.as_str(),
        "disabled"
            | "checked"
            | "selected"
            | "readonly"
            | "required"
            | "hidden"
            | "multiple"
            | "autofocus"
            | "open"
            | "controls"
            | "inert"
            | "novalidate"
            | "autoplay"
            | "loop"
            | "muted"
            | "reversed"
    ) && let Value::Bool(flag) = value
    {
        return Ok(if flag {
            format!(" {name}")
        } else {
            String::new()
        });
    }
    let raw = value.text()?;
    if matches!(
        key.as_str(),
        "href" | "src" | "action" | "formaction" | "xlink:href" | "data" | "poster"
    ) {
        let url = raw
            .trim_start_matches(|c: char| c <= ' ')
            .replace(['\t', '\n', '\r'], "");
        let first = url.split(['/', '?', '#']).next().unwrap_or_default();
        if let Some((scheme, _)) = first.split_once(':')
            && !matches!(
                scheme.to_ascii_lowercase().as_str(),
                "https" | "http" | "mailto" | "tel"
            )
        {
            return Err(format!("Unsupported URL scheme in {name}"));
        }
    }
    Ok(format!(" {name}=\"{}\"", escape(&raw)))
}

impl Value {
    // Keep integer and text keys distinct, even when the text contains separators.
    fn row_key(self) -> Result<String> {
        match self {
            Self::Num(n) => Ok(n.to_string()),
            Self::Text(s) => Ok(serde_json::Value::String(s).to_string()),
            _ => Err("Expected a string or integer key in {#each}".into()),
        }
    }

    pub fn text(&self) -> Result<String> {
        Ok(match self {
            Self::Text(t) => t.clone(),
            Self::Num(n) => n.to_string(),
            Self::Bool(b) => b.to_string(),
            Self::Object(_) => return Err("Select a field to render an object".into()),
            Self::List(_) => return Err("Use {#each} to render lists".into()),
        })
    }
    pub fn boolean(&self) -> Result<bool> {
        if let Self::Bool(b) = self {
            Ok(*b)
        } else {
            Err("Expected a boolean condition".into())
        }
    }
}

fn binary(op: &str, a: Value, b: Value) -> Result<Value> {
    use Value::*;
    match (op, a, b) {
        ("==", x, y) => Ok(Bool(x == y)),
        ("!=", x, y) => Ok(Bool(x != y)),
        ("+", Text(x), y) => Ok(Text(x + &y.text()?)),
        ("+", x, Text(y)) => Ok(Text(x.text()? + &y)),
        ("&&", Bool(a), Bool(b)) => Ok(Bool(a && b)),
        ("||", Bool(a), Bool(b)) => Ok(Bool(a || b)),
        (op, Num(a), Num(b)) => match op {
            "<" => Ok(Bool(a < b)),
            ">" => Ok(Bool(a > b)),
            "<=" => Ok(Bool(a <= b)),
            ">=" => Ok(Bool(a >= b)),
            _ => match op {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                "/" => a.checked_div(b),
                "%" => a.checked_rem(b),
                _ => None,
            }
            .map(Num)
            .ok_or_else(|| "Invalid arithmetic or integer overflow".into()),
        },
        _ => Err(format!("Incompatible operands for '{op}'")),
    }
}
impl Expr {
    pub fn eval(&self, env: &Env, params: &Params) -> Result<Value> {
        self.evaluate(
            env,
            Request {
                params,
                messages: None,
                query: &Query::default(),
            },
        )
    }

    fn evaluate(&self, env: &Env, request: Request<'_>) -> Result<Value> {
        Ok(match self {
            Self::Lit(v) => v.clone(),
            Self::Await(source, branch) => {
                // Initial HTML can only contain the pending state of a GET.
                let pending = *branch == "pending"
                    && matches!(source.evaluate(env, request)?,
                    Value::Object(obj) if obj.get("loading") == Some(&Value::Bool(true)));
                Value::List(if pending {
                    vec![Value::Bool(true)]
                } else {
                    vec![]
                })
            }
            Self::Invoke(..) => return Err("Requests require an event".into()),
            Self::Var(k) => env
                .get(k)
                .ok_or_else(|| format!("Unknown binding '{k}'"))?
                .clone(),
            Self::Field(base, k) => {
                let Value::Object(mut object) = base.evaluate(env, request)? else {
                    return Err(format!("Expected object before .{k}"));
                };
                if object.contains_key("$pending") {
                    return Ok(Value::Text(String::new()));
                }
                if matches!(base.as_ref(),Self::Field(form,field) if matches!(form.as_ref(),Self::Var(name) if name=="form") && field=="errors")
                {
                    return Ok(object.remove(k).unwrap_or(Value::Text(String::new())));
                }
                object
                    .remove(k)
                    .ok_or_else(|| format!("Missing field {k}"))?
            }
            Self::Translate(k) => {
                Value::Text(request.messages.and_then(|m| m.get(k)).unwrap_or(k).clone())
            }
            Self::Param(k) => Value::Text(request.params.get(k).cloned().unwrap_or_default()),
            Self::Query(k, false) => Value::Text(request.query.get(k).unwrap_or_default().into()),
            Self::Query(k, true) => Value::List(
                request
                    .query
                    .all(k)
                    .iter()
                    .cloned()
                    .map(Value::Text)
                    .collect(),
            ),
            Self::Array(items) => Value::List(
                items
                    .iter()
                    .map(|item| item.evaluate(env, request))
                    .collect::<Result<_>>()?,
            ),
            Self::If(test, yes, no) => {
                let chosen = if test.evaluate(env, request)?.boolean()? {
                    yes
                } else {
                    no
                };
                chosen.evaluate(env, request)?
            }
            Self::Not(e) => Value::Bool(!e.evaluate(env, request)?.boolean()?),
            Self::Classes(base, directives) => {
                let Value::Text(base) = base.evaluate(env, request)? else {
                    return Err("Expected text in class with class directives".into());
                };
                let mut seen = BTreeSet::new();
                let mut names = Vec::new();
                for name in base.split_ascii_whitespace() {
                    if seen.insert(name) {
                        names.push(name);
                    }
                }
                for (name, condition) in directives {
                    if condition.evaluate(env, request)?.boolean()? && seen.insert(name) {
                        names.push(name);
                    }
                }
                Value::Text(names.join(" "))
            }
            Self::TextMethod(name, receiver, arg) => {
                let receiver = receiver.evaluate(env, request)?;
                let arg = arg.as_ref().map(|a| a.evaluate(env, request)).transpose()?;
                if let Value::List(mut items) = receiver {
                    return Ok(match (*name, arg) {
                        ("at", Some(Value::Num(i))) => usize::try_from(i)
                            .ok()
                            .and_then(|index| items.get(index).cloned())
                            .unwrap_or_else(|| Value::Text(String::new())),
                        ("sort_by", Some(Value::Num(column))) => rows::sort(items, column)?,
                        ("filter_rows", Some(Value::Text(term))) => rows::filter(items, &term)?,
                        ("push", Some(item)) => {
                            items.push(item);
                            Value::List(items)
                        }
                        ("remove", Some(Value::Num(i))) => {
                            if let Ok(index) = usize::try_from(i)
                                && index < items.len()
                            {
                                items.remove(index);
                            }
                            Value::List(items)
                        }
                        ("reverse", None) => {
                            items.reverse();
                            Value::List(items)
                        }
                        ("clear", None) => Value::List(Vec::new()),
                        ("len", None) => Value::Num(items.len() as i64),
                        ("is_empty", None) => Value::Bool(items.is_empty()),
                        (
                            "contains",
                            Some(value @ (Value::Text(_) | Value::Num(_) | Value::Bool(_))),
                        ) => Value::Bool(items.contains(&value)),
                        ("contains", _) => {
                            return Err("Expected a scalar value in list.contains()".into());
                        }
                        ("join", Some(Value::Text(separator))) => {
                            let mut result = String::new();
                            for (i, item) in items.iter().enumerate() {
                                if i != 0 {
                                    result.push_str(&separator);
                                }
                                result.push_str(&item.text()?);
                            }
                            Value::Text(result)
                        }
                        ("join", _) => return Err("Expected a text separator for .join()".into()),
                        _ => return Err(format!("Expected text before .{name}()")),
                    });
                }
                if *name == "join" {
                    return Err("Expected a list before .join()".into());
                }
                let Value::Text(text) = receiver else {
                    return Err(format!("Expected text or a list before .{name}()"));
                };
                match (*name, arg) {
                    ("len", None) => Value::Num(text.chars().count() as i64),
                    ("split", Some(Value::Text(s))) => Value::List(if s.is_empty() {
                        text.chars().map(|ch| Value::Text(ch.to_string())).collect()
                    } else {
                        text.split(&s)
                            .map(|part| Value::Text(part.into()))
                            .collect()
                    }),
                    ("at", Some(Value::Num(i))) => Value::Text(
                        usize::try_from(i)
                            .ok()
                            .and_then(|index| text.chars().nth(index))
                            .map(|c| c.to_string())
                            .unwrap_or_default(),
                    ),
                    ("epoch_days", None) => calendar::days(&text)?,
                    ("month", Some(Value::Num(offset))) => calendar::month(&text, offset)?,
                    ("trim", None) => Value::Text(text.trim().to_owned()),
                    ("to_lowercase", None) => Value::Text(text.to_lowercase()),
                    ("to_uppercase", None) => Value::Text(text.to_uppercase()),
                    ("is_empty", None) => Value::Bool(text.is_empty()),
                    ("contains", Some(Value::Text(s))) => Value::Bool(text.contains(&s)),
                    ("starts_with", Some(Value::Text(s))) => Value::Bool(text.starts_with(&s)),
                    ("ends_with", Some(Value::Text(s))) => Value::Bool(text.ends_with(&s)),
                    _ => return Err(format!("Expected a text argument for .{name}()")),
                }
            }
            Self::Bin(op, a, b) => {
                let lhs = a.evaluate(env, request)?;
                if (op == "&&" && lhs == Value::Bool(false))
                    || (op == "||" && lhs == Value::Bool(true))
                {
                    return Ok(lhs);
                }
                binary(op, lhs, b.evaluate(env, request)?)?
            }
        })
    }
}

pub struct Renderer<'a> {
    pub templates: &'a Templates,
    pub params: &'a Params,
}
impl Renderer<'_> {
    pub fn render(&self, name: &str, slot: &str) -> Result<String> {
        self.document(name, slot, &[])
    }

    pub fn document(&self, name: &str, slot: &str, layouts: &[String]) -> Result<String> {
        self.document_with(name, slot, layouts, ParamsData::new())
    }
    pub fn document_with(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
    ) -> Result<String> {
        Ok(self
            .fragment_with(name, slot, layouts, data)?
            .document(None, None))
    }

    pub fn fragment_with(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
    ) -> Result<Fragment> {
        self.fragment_in(name, slot, layouts, data, RenderMode::Hybrid)
    }

    pub fn fragment_in(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
        mode: RenderMode,
    ) -> Result<Fragment> {
        self.fragment_for(name, slot, layouts, data, mode, &Query::default())
    }

    pub fn fragment_for(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
        mode: RenderMode,
        query: &Query,
    ) -> Result<Fragment> {
        self.render_fragment(name, slot, layouts, data, mode, query, false)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_fragment(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
        mode: RenderMode,
        query: &Query,
        inspect: bool,
    ) -> Result<Fragment> {
        self.render_localized(name, slot, layouts, data, mode, query, inspect, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_localized(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
        mode: RenderMode,
        query: &Query,
        inspect: bool,
        messages: Option<&BTreeMap<String, String>>,
    ) -> Result<Fragment> {
        self.render_islands(
            name,
            slot,
            layouts,
            data,
            mode,
            query,
            inspect,
            messages,
            &BTreeMap::new(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_islands(
        &self,
        name: &str,
        slot: &str,
        layouts: &[String],
        data: ParamsData,
        mode: RenderMode,
        query: &Query,
        inspect: bool,
        messages: Option<&BTreeMap<String, String>>,
        islands: &BTreeMap<String, String>,
    ) -> Result<Fragment> {
        let session = Session {
            islands,
            auth: data.get("$auth").cloned().zip(data.get("form").cloned()),
            templates: self.templates,
            request: Request {
                params: self.params,
                messages,
                query,
            },
        };
        let mut client = Client::default();
        client.fragment.mode = mode;
        client.inspect = inspect && mode != RenderMode::Server;
        let mut html = session.template(
            name,
            Scope {
                values: data,
                ..Default::default()
            },
            &Slots::with_default(Markup {
                html: slot.to_owned(),
                ..Markup::default()
            }),
            0,
            &mut client,
        )?;
        for layout in layouts {
            html = session.template(
                layout,
                Scope::default(),
                &Slots::with_default(html),
                0,
                &mut client,
            )?;
        }
        if mode == RenderMode::Client {
            html.flush();
            client
                .fragment
                .program
                .push(serde_json::json!(["view", html.parts]));
        } else {
            client.fragment.html = html.html;
        }
        Ok(client.fragment)
    }
}

struct Session<'a> {
    islands: &'a BTreeMap<String, String>,
    auth: Option<(Value, Value)>,
    templates: &'a Templates,
    request: Request<'a>,
}

impl Session<'_> {
    fn template(
        &self,
        name: &str,
        mut scope: Scope,
        slots: &Slots,
        depth: usize,
        client: &mut Client,
    ) -> Result<Markup> {
        if depth > 64 {
            return Err("Component nesting limit reached".into());
        }
        let inherited_form = self.auth.is_some() && !scope.values.contains_key("form");
        // Share request auth and form state across layouts and components,
        // without exposing unrelated loader data or overriding component props.
        if let Some((auth, form)) = &self.auth {
            scope
                .values
                .entry("$auth".into())
                .or_insert_with(|| auth.clone());
            scope
                .values
                .entry("form".into())
                .or_insert_with(|| form.clone());
        }
        let mut html = Markup::default();
        let ops = self
            .templates
            .get(name)
            .ok_or_else(|| format!("Missing template {name}"))?;
        // Numeric boundaries survive slot composition and client-side list cloning.
        let marker = client.inspect.then(|| {
            let id = client.push(serde_json::json!(["inspect", name, {}, {}]));
            html.html.push_str(&format!("<!--zd:{id}-->"));
            id
        });
        if let Some(id) = marker
            && depth > 0
        {
            for (key, binding) in &scope.refs {
                client.fragment.program[id][2][key] = serde_json::json!(["ref", binding]);
            }
        }
        let mut frame = Frame {
            renderer: self,
            inherited_form,
            name,
            slots,
            depth,
            client,
        };
        frame
            .run(ops, &mut scope, &mut html)
            .map_err(|e| format!("{name}: {e}"))?;
        if let Some(id) = marker {
            let info = &mut client.fragment.program[id];
            for op in ops {
                match op {
                    Op::State(k, _) | Op::Shared(k, ..) | Op::Let(k, _) => {
                        if let Some(binding) = scope.refs.get(k) {
                            info[3][k] = serde_json::json!(binding);
                        }
                    }
                    Op::MutableProp(k, _) | Op::DefaultProp(k, _) => {
                        if let Some(binding) = scope.refs.get(k) {
                            info[2][k] = serde_json::json!(["ref", binding]);
                        }
                    }
                    _ => {}
                }
            }
            html.html.push_str("<!--/zd-->");
        }
        Ok(html)
    }
}

// Client templates keep executable expressions separate from trusted literal
// markup. Compose slots structurally, without sentinel text in user data.
#[derive(Default)]
struct Markup {
    html: String,
    parts: Vec<serde_json::Value>,
}

impl Markup {
    fn flush(&mut self) {
        if !self.html.is_empty() {
            self.parts.push(std::mem::take(&mut self.html).into());
        }
    }
    fn append(&mut self, other: &Self) {
        if !other.parts.is_empty() {
            self.flush();
            self.parts.extend_from_slice(&other.parts);
        }
        self.html.push_str(&other.html);
    }
}

#[derive(Default)]
struct Slots {
    default: Option<Markup>,
    named: BTreeMap<String, Markup>,
}

impl Slots {
    fn with_default(content: Markup) -> Self {
        let present = !content.parts.is_empty() || !content.html.trim().is_empty();
        Self {
            default: present.then_some(content),
            ..Self::default()
        }
    }

    fn get(&self, name: &str) -> Option<&Markup> {
        if name.is_empty() {
            self.default.as_ref()
        } else {
            self.named.get(name)
        }
    }
}

struct Frame<'a, 'b> {
    renderer: &'a Session<'b>,
    inherited_form: bool,
    name: &'a str,
    slots: &'a Slots,
    depth: usize,
    client: &'a mut Client,
}
impl Frame<'_, '_> {
    fn supplied(&self, scope: &Scope, key: &str) -> bool {
        // An implicit request form is not an explicit prop from the caller.
        scope.values.contains_key(key) && !(key == "form" && self.inherited_form)
    }

    fn run(&mut self, ops: &[Op], scope: &mut Scope, markup: &mut Markup) -> Result<()> {
        let request = self.renderer.request;
        let mode = self.client.fragment.mode;
        for op in ops {
            let out = &mut markup.html;
            match op {
                Op::Head(fields) => {
                    let fragment = &mut self.client.fragment;
                    for (field, expr) in fields {
                        let value = expr.evaluate(&scope.values, request)?.text()?;
                        match field.as_str() {
                            "title" if !value.trim().is_empty() => fragment.title = Some(value),
                            "description" => fragment.description = Some(value),
                            "image" | "canonical" if !seo_url(&value) => {
                                return Err(format!("Expected a local or HTTP(S) URL for {field}"));
                            }
                            "image" => fragment.image = Some(value),
                            "canonical" => fragment.canonical = Some(value),
                            "type" => fragment.og_type = Some(value),
                            "markdown" if local_path(&value) => fragment.markdown = Some(value),
                            "markdown" => return Err("Expected a local Markdown URL".into()),
                            _ => {}
                        }
                    }
                }
                Op::Script(src, kind, defer) => {
                    let scripts = &mut self.client.fragment.scripts;
                    if !scripts.iter().any(|s| s.0 == *src) {
                        scripts.push((src.clone(), kind.clone(), *defer));
                    }
                }
                Op::Html(s) if s == ">" => self.client.close_tag(out),
                Op::Html(s) => out.push_str(s),
                Op::RowKey => self.client.row_attribute(out),
                Op::Slot(name, fallback) => {
                    if let Some(content) = self.slots.get(name) {
                        markup.append(content);
                    } else if !fallback.is_empty() {
                        self.run(fallback, scope, markup)?;
                    }
                }
                Op::Print(e) => {
                    if e.reactive(scope) {
                        out.push_str("<z-text");
                        self.client.watch("#text", e, scope, request)?;
                        self.client.close_tag(out);
                        if mode != RenderMode::Client && !self.client.prototype {
                            out.push_str(&escape(&e.evaluate(&scope.values, request)?.text()?));
                        }
                        out.push_str("</z-text>");
                    } else if mode == RenderMode::Client {
                        markup.flush();
                        markup.parts.push(e.instruction(scope, request)?);
                    } else {
                        out.push_str(&escape(&e.evaluate(&scope.values, request)?.text()?))
                    }
                }
                Op::Attr(name, _)
                    if self.client.selection.is_some() && name.eq_ignore_ascii_case("selected") => {
                }
                Op::Attr(name, e) => {
                    self.client.fragment.actions |= name == "data-zidren-action";
                    if (mode != RenderMode::Client && !self.client.prototype) || !e.reactive(scope)
                    {
                        out.push_str(&attribute(name, e.evaluate(&scope.values, request)?)?);
                    }
                    if e.reactive(scope) {
                        self.client.watch(name, e, scope, request)?
                    }
                }
                Op::Poll(k, interval) => {
                    if mode != RenderMode::Server {
                        let id = scope.refs.get(k).ok_or("Missing resource for polling")?;
                        self.client.push(serde_json::json!(["poll", id, interval]));
                    }
                }
                Op::Live(k, path, socket) => {
                    if self.client.prototype {
                        return Err("Declare realtime connections outside a reactive list".into());
                    }
                    if mode == RenderMode::Server {
                        return Err("Realtime bindings require hybrid or client rendering".into());
                    }
                    let initial =
                        serde_json::json!({"connected":false,"loading":true,"error":"","data":""});
                    scope
                        .values
                        .insert(k.clone(), Value::try_from(initial.clone())?);
                    let id = self
                        .client
                        .push(serde_json::json!(["live", path, initial, socket]));
                    scope.refs.insert(k.clone(), id);
                }
                Op::Resource(k, ..) | Op::ReactiveResource(k, ..) | Op::Http(k) => {
                    let (path, write, ttl) = match op {
                        Op::Resource(_, path, write, ttl) => (path.as_str(), *write, *ttl),
                        Op::ReactiveResource(_, path, _, ttl, _) => (path.as_str(), false, *ttl),
                        _ => ("", true, 0),
                    };
                    if self.client.prototype {
                        return Err("Declare resources outside a reactive list".into());
                    }
                    let initial = serde_json::json!({"loading": !write, "error":"", "status":0, "data":{"$pending":true}});
                    scope
                        .values
                        .insert(k.clone(), Value::try_from(initial.clone())?);
                    if mode != RenderMode::Server {
                        let mut instruction =
                            serde_json::json!(["resource", path, initial, write, ttl]);
                        if let Op::ReactiveResource(_, _, inputs, _, debounce) = op {
                            let fields = inputs
                                .iter()
                                .map(|expr| expr.instruction(scope, request))
                                .collect::<Result<Vec<_>>>()?;
                            instruction
                                .as_array_mut()
                                .unwrap()
                                .extend([serde_json::json!(debounce), serde_json::json!(fields)]);
                        }
                        let id = self.client.push(instruction);
                        scope.refs.insert(k.clone(), id);
                    }
                }
                Op::Shared(k, name, context, initial) => {
                    if self.client.prototype && initial.is_some() {
                        return Err("Initialize shared state outside a reactive list".into());
                    }
                    let existing = if *context {
                        scope.context.get(name)
                    } else {
                        self.client.stores.get(name)
                    }
                    .cloned();
                    let (value, id) = if let Some((value, id)) = existing
                        && (!context || initial.is_none())
                    {
                        (value, id)
                    } else {
                        let value = initial
                            .as_ref()
                            .ok_or_else(|| format!("Missing shared value '{name}'"))?
                            .evaluate(&scope.values, request)?;
                        let id = if mode == RenderMode::Server {
                            None
                        } else {
                            Some(self.client.state(
                                if *context { self.name } else { "$store" },
                                name,
                                &value,
                            )?)
                        };
                        let entry = (value.clone(), id);
                        if *context {
                            scope.context.insert(name.clone(), entry);
                        } else {
                            self.client.stores.insert(name.clone(), entry);
                        }
                        (value, id)
                    };
                    if let Some(id) = id {
                        scope.refs.insert(k.clone(), id);
                    }
                    scope.values.insert(k.clone(), value);
                }
                Op::Hook(..) if mode == RenderMode::Server => {}
                Op::Hook(name, body) => self.client.event(name, body, scope, request)?,
                Op::MutableProp(k, default) => {
                    if !self.supplied(scope, k) {
                        let initial = default
                            .as_ref()
                            .ok_or_else(|| format!("Missing required prop '{k}'"))?
                            .evaluate(&scope.values, request)?;
                        scope.values.insert(k.clone(), initial);
                    }
                    // Bound props already point at the caller's state, even across wrappers.
                    if mode != RenderMode::Server && !scope.refs.contains_key(k) {
                        let id = self.client.state(self.name, k, &scope.values[k])?;
                        scope.refs.insert(k.clone(), id);
                    }
                }
                Op::DefaultProp(k, _) if self.supplied(scope, k) => continue,
                Op::DefaultProp(k, e) | Op::Let(k, e) | Op::State(k, e) => {
                    let value = if self.client.prototype
                        && !matches!(op, Op::State(..))
                        && e.reactive(scope)
                    {
                        Value::Text(String::new())
                    } else {
                        e.evaluate(&scope.values, request)?
                    };
                    if matches!(op, Op::State(..)) && mode != RenderMode::Server {
                        scope
                            .refs
                            .insert(k.clone(), self.client.state(self.name, k, &value)?);
                    } else if e.reactive(scope) {
                        let js = self.client.derive(e, scope, request)?;
                        scope.refs.insert(k.clone(), js);
                    }
                    scope.values.insert(k.clone(), value);
                }
                Op::CopyTarget(id) => {
                    if mode != RenderMode::Server {
                        self.client.target(serde_json::json!(["copy", id]));
                    }
                }
                Op::FocusGroup(group) => {
                    if mode != RenderMode::Server {
                        out.push_str(" data-zidren-focus");
                        self.client.target(serde_json::json!(["focus", group]));
                    }
                }
                Op::Event(..) if mode == RenderMode::Server => {}
                Op::Event(name, body) => self.client.event(name, body, scope, request)?,
                Op::Bind(attr, k) => {
                    if !matches!(attr.as_str(), "indeterminate" | "drag") {
                        out.push_str(&attribute(attr, scope.values[k].clone())?);
                    }
                    if mode != RenderMode::Server {
                        self.client.bind(attr, k, scope)?;
                    }
                }
                Op::Textarea(key) => {
                    if mode != RenderMode::Server {
                        self.client.bind("value", key, scope)?;
                    }
                    self.client.close_tag(out);
                    let value = scope.values[key].text()?;
                    // The HTML parser strips the first line break after <textarea>.
                    if value.starts_with(['\n', '\r']) {
                        out.push('\n');
                    }
                    out.push_str(&escape(&value));
                }
                Op::Select {
                    key,
                    multiple,
                    body,
                } => {
                    let selection = match (&scope.values[key], multiple) {
                        (Value::List(items), true) => items
                            .iter()
                            .map(|item| match item {
                                Value::Text(value) => Ok(value.clone()),
                                _ => Err("A multiple select requires a list of strings".to_owned()),
                            })
                            .collect::<Result<BTreeSet<_>>>()?,
                        (value @ (Value::Text(_) | Value::Num(_)), false) => {
                            BTreeSet::from([value.text()?])
                        }
                        (_, true) => {
                            return Err(format!(
                                "A multiple select requires a list of strings in '{key}'"
                            ));
                        }
                        (_, false) => {
                            return Err(format!(
                                "A select requires a string or integer in '{key}'"
                            ));
                        }
                    };
                    if mode != RenderMode::Server {
                        self.client.bind(
                            if *multiple {
                                "selectedOptions"
                            } else {
                                "value"
                            },
                            key,
                            scope,
                        )?;
                    }
                    self.client.close_tag(out);
                    let previous = self.client.selection.replace(selection);
                    self.run(body, scope, markup)?;
                    self.client.selection = previous;
                }
                Op::Selected(value) => {
                    if let Some(selected) = &self.client.selection
                        && selected.contains(&value.evaluate(&scope.values, request)?.text()?)
                    {
                        out.push_str(" selected");
                    }
                }
                Op::Group {
                    key,
                    option,
                    multiple,
                } => {
                    let value = option.evaluate(&scope.values, request)?;
                    let scalar =
                        |v: &Value| matches!(v, Value::Text(_) | Value::Num(_) | Value::Bool(_));
                    if !scalar(&value) {
                        return Err("bind:group requires a scalar option value".into());
                    }
                    let selected = match (&scope.values[key], multiple) {
                        (Value::List(items), true) if items.iter().all(scalar) => {
                            items.contains(&value)
                        }
                        (current, false) if scalar(current) => current == &value,
                        (_, true) => {
                            return Err(format!(
                                "Checkbox bind:group requires a list of scalar values in '{key}'"
                            ));
                        }
                        (_, false) => {
                            return Err(format!(
                                "Radio bind:group requires a scalar value in '{key}'"
                            ));
                        }
                    };
                    if mode != RenderMode::Server {
                        self.client.group(key, option, scope, request)?;
                    }
                    out.push_str(&attribute("value", value)?);
                    if selected {
                        out.push_str(" checked");
                    }
                }
                Op::Boundary(body, fallback) => {
                    // A failed subtree must not leave bindings, stores or partial HTML behind.
                    let snapshot = self.client.clone();
                    let mut content = Markup::default();
                    match self.run(body, &mut scope.clone(), &mut content) {
                        Err(_) => {
                            *self.client = snapshot;
                            self.run(fallback, &mut scope.clone(), markup)?;
                        }
                        Ok(()) if mode == RenderMode::Server => markup.append(&content),
                        Ok(()) => {
                            let mut backup = Markup::default();
                            // Build the inert fallback separately. Errors in an unused
                            // fallback must not replace a healthy component.
                            let saved = self.client.clone();
                            self.client.fragment.mode = RenderMode::Server;
                            let result = self.run(fallback, &mut scope.clone(), &mut backup);
                            *self.client = saved;
                            if result.is_err() {
                                markup.append(&content);
                            } else {
                                markup
                                    .html
                                    .push_str("<zidren-boundary><template data-zidren-fallback>");
                                markup.append(&backup);
                                markup.html.push_str("</template>");
                                markup.append(&content);
                                markup.html.push_str("</zidren-boundary>");
                            }
                        }
                    }
                }
                Op::If(..) => {
                    let mut branch = op;
                    while let Op::If(test, yes, no) = branch {
                        let show = self.client.prototype && test.reactive(scope)
                            || test.evaluate(&scope.values, request)?.boolean()?;
                        if !test.reactive(scope) {
                            let body = if show { yes } else { no };
                            // Follow a static chain without copying the loader data for
                            // every failed condition. Only the selected body needs a scope.
                            if let [next @ Op::If(..)] = body.as_slice() {
                                branch = next;
                                continue;
                            }
                            if !body.is_empty() {
                                self.run(body, &mut scope.clone(), markup)?;
                            }
                            break;
                        }
                        for (hidden, cond, body) in [
                            (!show, Expr::Not(Box::new(test.clone())), yes),
                            (show, test.clone(), no),
                        ] {
                            if body.is_empty() {
                                continue;
                            }
                            let out = &mut markup.html;
                            out.push_str("<z-when");
                            self.client.row_attribute(out);
                            if hidden {
                                out.push_str(" hidden")
                            }
                            self.client.watch("hidden", &cond, scope, request)?;
                            self.client.close_tag(out);
                            self.run(body, &mut scope.clone(), markup)?;
                            markup.html.push_str("</z-when>");
                        }
                        break;
                    }
                }
                Op::Each {
                    list,
                    name,
                    index,
                    key,
                    body,
                    empty,
                } => {
                    // A nested reactive list has no item until the enclosing
                    // template mounts. Only its client instruction is needed.
                    let reactive = list.reactive(scope);
                    let items = if reactive && self.client.prototype {
                        Vec::new()
                    } else if let Value::List(items) = list.evaluate(&scope.values, request)? {
                        items
                    } else {
                        return Err("Expected list in {#each}".into());
                    };
                    if reactive {
                        let row_key = match key {
                            None => serde_json::json!(false),
                            Some((_, Expr::Var(k))) if k == name => serde_json::json!(true),
                            Some((_, Expr::Field(base, field))) if matches!(base.as_ref(), Expr::Var(k) if k == name) =>
                            {
                                serde_json::json!(field)
                            }
                            _ => return Err(
                                "Use the item or a field of the item as the key in a reactive list"
                                    .into(),
                            ),
                        };
                        let source = list.instruction(scope, request)?;
                        let first = items.first().cloned().unwrap_or(Value::Text(String::new()));
                        let mut local = scope.clone();
                        let item_id = self.client.local();
                        let index_id = self.client.local();
                        local.values.insert(name.clone(), first);
                        local.refs.insert(name.clone(), item_id);
                        if let Some(i) = index {
                            local.values.insert(i.clone(), Value::Num(0));
                            local.refs.insert(i.clone(), index_id);
                        }
                        let mut row = Markup::default();
                        let mut fallback = Markup::default();
                        let outer = self.client.prototype;
                        self.client.prototype = true;
                        self.client.fragment.mode = RenderMode::Hybrid;
                        self.run(body, &mut local, &mut row)?;
                        self.run(empty, &mut scope.clone(), &mut fallback)?;
                        self.client.fragment.mode = mode;
                        self.client.prototype = outer;
                        self.client.target(serde_json::json!([
                            "each",
                            source,
                            [item_id, index_id, row_key, row.html, fallback.html]
                        ]));
                        markup.html.push_str("<template");
                        self.client.close_tag(&mut markup.html);
                        markup.html.push_str("</template>");
                        if mode == RenderMode::Hybrid && !outer {
                            let mut ssr = Client::default();
                            ssr.fragment.mode = RenderMode::Server;
                            let saved = std::mem::replace(self.client, ssr);
                            let mut initial = scope.clone();
                            initial.refs.clear();
                            self.run(std::slice::from_ref(op), &mut initial, markup)?;
                            *self.client = saved;
                        }
                        markup
                            .html
                            .push_str("<template data-zidren-end></template>");
                        continue;
                    }
                    let keyed = if let Some((site, key)) = key {
                        if key.reactive(scope) {
                            return Err("Use an immutable key with {#each}".into());
                        }
                        Some((self.client.instance(self.name, &format!("#{site}")), key))
                    } else {
                        None
                    };
                    if items.is_empty() {
                        if !empty.is_empty() {
                            self.run(empty, &mut scope.clone(), markup)?;
                        }
                        continue;
                    }
                    let mut seen = BTreeSet::new();
                    // Loop bindings are local to the block. Reuse its scope across
                    // rows so the loader's entire list is cloned only once.
                    let mut local = scope.clone();
                    for (position, item) in items.into_iter().enumerate() {
                        local.values.insert(name.clone(), item);
                        if let Some(index) = index {
                            local
                                .values
                                .insert(index.clone(), Value::Num(position as i64));
                        }
                        let Some((list_id, key)) = &keyed else {
                            self.run(body, &mut local, markup)?;
                            continue;
                        };
                        let id = key.evaluate(&local.values, request)?.row_key()?;
                        if !seen.insert(id.clone()) {
                            return Err(format!("Duplicate key {id} in {{#each}} for '{name}'"));
                        }
                        let row = format!("{list_id}/{id}/");
                        let parent = std::mem::replace(&mut self.client.row, row);
                        self.run(body, &mut local, markup)?;
                        self.client.row = parent;
                    }
                }
                Op::Component(name, props, children) => {
                    let mut inner = Slots::default();
                    // The script is the only place that declares template bindings.
                    // Children read the caller's scope and loops create their own.
                    for (slot, body) in children {
                        let mut content = Markup::default();
                        self.run(body, scope, &mut content)?;
                        if slot.is_empty() {
                            inner.default = Some(content);
                        } else {
                            inner.named.insert(slot.clone(), content);
                        }
                    }
                    let mut props_scope = Scope {
                        context: scope.context.clone(),
                        ..Scope::default()
                    };
                    for (key, prop) in props {
                        let value = match prop {
                            Prop::Bind(source) => {
                                if mode != RenderMode::Server {
                                    let id = scope
                                        .refs
                                        .get(source)
                                        .ok_or_else(|| format!("Missing state '{source}'"))?;
                                    props_scope.refs.insert(key.clone(), *id);
                                }
                                scope
                                    .values
                                    .get(source)
                                    .ok_or_else(|| format!("Missing binding '{source}'"))?
                                    .clone()
                            }
                            Prop::Read(e) | Prop::Initial(e) => {
                                let value = if self.client.prototype
                                    && matches!(prop, Prop::Read(_))
                                    && e.reactive(scope)
                                {
                                    Value::Text(String::new())
                                } else {
                                    e.evaluate(&scope.values, request)?
                                };
                                if matches!(prop, Prop::Read(_)) && e.reactive(scope) {
                                    props_scope.refs.insert(
                                        key.clone(),
                                        self.client.derive(e, scope, request)?,
                                    );
                                }
                                value
                            }
                        };
                        props_scope.values.insert(key.clone(), value);
                    }
                    if mode == RenderMode::Server
                        && let Some(when) = self.renderer.islands.get(name)
                    {
                        if props.iter().any(|(_, p)| matches!(p, Prop::Bind(_))) {
                            return Err("Island props must be independent of parent state".into());
                        }
                        let mut island = Client::default();
                        props_scope.refs.clear();
                        let content = self.renderer.template(
                            name,
                            props_scope,
                            &inner,
                            self.depth + 1,
                            &mut island,
                        )?;
                        if island.fragment.actions || !island.fragment.scripts.is_empty() {
                            return Err(
                                "Islands cannot own enhanced forms or layout scripts".into()
                            );
                        }
                        let program =
                            escape(&serde_json::to_string(&island.fragment.program).unwrap());
                        markup.html.push_str(&format!(r#"<zidren-island data-when="{when}" data-program="{program}">{}</zidren-island>"#,content.html));
                        let scripts = &mut self.client.fragment.scripts;
                        if !scripts.iter().any(|(s, _, _)| s == "/_zidren/islands.js") {
                            scripts.push((
                                "/_zidren/islands.js".into(),
                                Some("module".into()),
                                false,
                            ));
                        }
                        continue;
                    }
                    let start = self.client.fragment.program.len();
                    let component = self.renderer.template(
                        name,
                        props_scope,
                        &inner,
                        self.depth + 1,
                        self.client,
                    )?;
                    if self.client.inspect {
                        // Never serialize loader objects or unbound server expressions.
                        let info = &mut self.client.fragment.program[start];
                        for (key, prop) in props {
                            if !info[2][key].is_null() {
                                continue;
                            }
                            info[2][key] = match prop {
                                Prop::Read(Expr::Lit(v)) | Prop::Initial(Expr::Lit(v)) => {
                                    serde_json::json!(["lit", client::literal(v).ok()])
                                }
                                _ => serde_json::json!(["lit", "<static>"]),
                            };
                        }
                    }
                    markup.append(&component);
                }
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn at_indexes_unicode_and_lists() {
        let read = |value, i| {
            Expr::TextMethod(
                "at",
                Box::new(Expr::Lit(value)),
                Some(Box::new(Expr::Lit(Value::Num(i)))),
            )
            .eval(&Default::default(), &Default::default())
            .unwrap()
        };
        assert_eq!(read(Value::Text("⭐ab".into()), 1), Value::Text("a".into()));
        assert_eq!(read(Value::List(vec![Value::Num(2)]), 0), Value::Num(2));
        assert_eq!(read(Value::List(vec![]), -1), Value::Text(String::new()));
    }
    #[test]
    fn inspector_is_opt_in() {
        let templates = Templates::from([
            (
                "/".into(),
                vec![Op::Component("Counter".into(), vec![], vec![])],
            ),
            (
                "Counter".into(),
                vec![Op::State("count".into(), Expr::Lit(Value::Num(1)))],
            ),
        ]);
        let renderer = Renderer {
            templates: &templates,
            params: &Default::default(),
        };
        for mode in [RenderMode::Hybrid, RenderMode::Client] {
            let render = |enabled| {
                renderer
                    .render_fragment(
                        "/",
                        "",
                        &[],
                        Default::default(),
                        mode,
                        &Query::default(),
                        enabled,
                    )
                    .unwrap()
            };
            let prod = render(false);
            let payload = prod.payload("").to_string();
            for text in [payload, prod.page(None, None, true)] {
                for marker in [
                    "<!--zd:",
                    "__zidrenDevtools",
                    "inspectMount",
                    r#""inspect""#,
                ] {
                    assert!(!text.contains(marker));
                }
            }
            let dev = render(true);
            assert_eq!(dev.program[1][1], "Counter");
            assert_eq!(dev.program[1][3]["count"], 2);
            assert!(dev.development(true, 1).contains("window.__zidrenDevtools"));
        }
    }

    #[test]
    fn escape_html() {
        assert_eq!(escape("<>&\"'"), "&lt;&gt;&amp;&quot;&#39;")
    }
    #[test]
    fn safe_math() {
        assert!(binary("/", Value::Num(2), Value::Num(0)).is_err())
    }
    #[test]
    fn attribute_context() {
        assert_eq!(attribute("hidden", Value::Bool(false)).unwrap(), "");
        assert_eq!(
            attribute("aria-hidden", Value::Bool(false)).unwrap(),
            " aria-hidden=\"false\""
        );
        assert!(attribute("href", Value::Text("java\nscript:alert(1)".into())).is_err());
        assert_eq!(
            attribute("href", Value::Text("/a?x=1&y=2".into())).unwrap(),
            " href=\"/a?x=1&amp;y=2\""
        );
    }
}
