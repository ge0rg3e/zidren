mod client;
pub use client::Fragment;
use client::{Client, Scope};
use std::collections::BTreeMap;

pub type Params = BTreeMap<String, String>;
pub type Templates = BTreeMap<String, Vec<Op>>;
pub type Bindings = Vec<(String, Expr)>;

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
    Lit(Value),
    Var(String),
    Param(String),
    Field(Box<Expr>, String),
    Array(Vec<Expr>),
    Bin(String, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

#[derive(Debug)]
pub enum Op {
    Head(Bindings),
    Script(String, Option<String>, bool),
    Html(String),
    Print(Expr),
    Attr(String, Expr),
    Let(String, Expr),
    State(String, Expr),
    Event(String, Bindings),
    Bind(String, String),
    Slot,
    If(Expr, Vec<Op>, Vec<Op>),
    Each(Expr, String, Vec<Op>),
    Component(String, Bindings, Vec<Op>),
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
        Ok(match self {
            Self::Lit(v) => v.clone(),
            Self::Var(k) => env
                .get(k)
                .ok_or_else(|| format!("Unknown binding '{k}'"))?
                .clone(),
            Self::Field(base, k) => {
                let Value::Object(mut object) = base.eval(env, params)? else {
                    return Err(format!("Expected object before .{k}"));
                };
                object
                    .remove(k)
                    .ok_or_else(|| format!("Missing field {k}"))?
            }
            Self::Param(k) => Value::Text(params.get(k).cloned().unwrap_or_default()),
            Self::Array(items) => Value::List(
                items
                    .iter()
                    .map(|item| item.eval(env, params))
                    .collect::<Result<_>>()?,
            ),
            Self::Not(e) => Value::Bool(!e.eval(env, params)?.boolean()?),
            Self::Bin(op, a, b) => {
                let lhs = a.eval(env, params)?;
                if (op == "&&" && lhs == Value::Bool(false))
                    || (op == "||" && lhs == Value::Bool(true))
                {
                    return Ok(lhs);
                }
                binary(op, lhs, b.eval(env, params)?)?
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
        let mut client = Client::default();
        let mut html = self.template(
            name,
            Scope {
                values: data,
                ..Default::default()
            },
            slot,
            0,
            &mut client,
        )?;
        for layout in layouts {
            html = self.template(layout, Scope::default(), &html, 0, &mut client)?;
        }
        client.fragment.html = html;
        Ok(client.fragment)
    }

    fn template(
        &self,
        name: &str,
        mut scope: Scope,
        slot: &str,
        depth: usize,
        client: &mut Client,
    ) -> Result<String> {
        if depth > 64 {
            return Err("Component nesting limit reached".into());
        }
        let mut html = String::new();
        let ops = self
            .templates
            .get(name)
            .ok_or_else(|| format!("Missing template {name}"))?;
        let mut frame = Frame {
            renderer: self,
            name,
            slot,
            depth,
            client,
        };
        frame
            .run(ops, &mut scope, &mut html)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(html)
    }
}

struct Frame<'a, 'b> {
    renderer: &'a Renderer<'b>,
    name: &'a str,
    slot: &'a str,
    depth: usize,
    client: &'a mut Client,
}
impl Frame<'_, '_> {
    fn run(&mut self, ops: &[Op], scope: &mut Scope, out: &mut String) -> Result<()> {
        let params = self.renderer.params;
        for op in ops {
            match op {
                Op::Head(fields) => {
                    let fragment = &mut self.client.fragment;
                    for (field, expr) in fields {
                        let value = expr.eval(&scope.values, params)?.text()?;
                        match field.as_str() {
                            "title" if !value.trim().is_empty() => fragment.title = Some(value),
                            "description" => fragment.description = Some(value),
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
                Op::Slot => out.push_str(self.slot),
                Op::Print(e) => {
                    let value = escape(&e.eval(&scope.values, params)?.text()?);
                    if e.reactive(scope) {
                        out.push_str("<z-text");
                        self.client.watch("#text", e, scope, params)?;
                        self.client.close_tag(out);
                        out.push_str(&value);
                        out.push_str("</z-text>");
                    } else {
                        out.push_str(&value)
                    }
                }
                Op::Attr(name, e) => {
                    self.client.fragment.actions |= name == "data-zidren-action";
                    out.push_str(&attribute(name, e.eval(&scope.values, params)?)?);
                    if e.reactive(scope) {
                        self.client.watch(name, e, scope, params)?
                    }
                }
                Op::Let(k, e) | Op::State(k, e) => {
                    let value = e.eval(&scope.values, params)?;
                    if matches!(op, Op::State(..)) {
                        scope
                            .refs
                            .insert(k.clone(), self.client.state(self.name, k, &value)?);
                    } else if e.reactive(scope) {
                        let js = self.client.derive(e, scope, params)?;
                        scope.refs.insert(k.clone(), js);
                    }
                    scope.values.insert(k.clone(), value);
                }
                Op::Event(name, body) => self.client.event(name, body, scope, params)?,
                Op::Bind(attr, k) => {
                    out.push_str(&attribute(attr, scope.values[k].clone())?);
                    self.client.bind(attr, k, scope)?;
                }
                Op::If(test, yes, no) => {
                    let show = test.eval(&scope.values, params)?.boolean()?;
                    if test.reactive(scope) {
                        for (hidden, cond, body) in [
                            (!show, Expr::Not(Box::new(test.clone())), yes),
                            (show, test.clone(), no),
                        ] {
                            if body.is_empty() {
                                continue;
                            }
                            out.push_str("<z-when");
                            if hidden {
                                out.push_str(" hidden")
                            }
                            self.client.watch("hidden", &cond, scope, params)?;
                            self.client.close_tag(out);
                            self.run(body, &mut scope.clone(), out)?;
                            out.push_str("</z-when>");
                        }
                    } else {
                        self.run(if show { yes } else { no }, &mut scope.clone(), out)?
                    }
                }
                Op::Each(items, key, body) => {
                    if items.reactive(scope) {
                        return Err("Use an immutable list with {#each}".into());
                    }
                    let Value::List(items) = items.eval(&scope.values, params)? else {
                        return Err("Expected list in {#each}".into());
                    };
                    for item in items {
                        let mut local = scope.clone();
                        local.values.insert(key.clone(), item);
                        self.run(body, &mut local, out)?;
                    }
                }
                Op::Component(name, props, children) => {
                    let mut inner = String::new();
                    self.run(children, &mut scope.clone(), &mut inner)?;
                    let mut props_scope = Scope::default();
                    for (key, e) in props {
                        props_scope
                            .values
                            .insert(key.clone(), e.eval(&scope.values, params)?);
                        if e.reactive(scope) {
                            props_scope
                                .refs
                                .insert(key.clone(), self.client.derive(e, scope, params)?);
                        }
                    }
                    out.push_str(&self.renderer.template(
                        name,
                        props_scope,
                        &inner,
                        self.depth + 1,
                        self.client,
                    )?);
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
