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
}

#[derive(Debug, Clone)]
pub enum Expr {
    Lit(Value),
    Var(String),
    Param(String),
    Array(Vec<Expr>),
    Bin(String, Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
}

#[derive(Debug)]
pub enum Op {
    Html(String),
    Print(Expr),
    Attr(String, Expr),
    Let(String, Expr),
    Slot,
    If(Expr, Vec<Op>, Vec<Op>),
    Each(Expr, String, Vec<Op>),
    Component(String, Bindings, Vec<Op>),
}

pub fn escape(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

type Result<T> = std::result::Result<T, String>;
type Env = BTreeMap<String, Value>;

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
        self.template(name, Env::new(), slot, 0)
    }
    fn template(&self, name: &str, mut env: Env, slot: &str, depth: usize) -> Result<String> {
        if depth > 64 {
            return Err("Component nesting limit reached".into());
        }
        let mut html = String::new();
        let ops = self
            .templates
            .get(name)
            .ok_or_else(|| format!("Missing template {name}"))?;
        self.run(ops, &mut env, slot, depth, &mut html)
            .map_err(|e| format!("{name}: {e}"))?;
        Ok(html)
    }
    fn run(
        &self,
        ops: &[Op],
        env: &mut Env,
        slot: &str,
        depth: usize,
        out: &mut String,
    ) -> Result<()> {
        for op in ops {
            match op {
                Op::Html(s) => out.push_str(s),
                Op::Slot => out.push_str(slot),
                Op::Print(e) => out.push_str(&escape(&e.eval(env, self.params)?.text()?)),
                Op::Attr(name, e) => out.push_str(&attribute(name, e.eval(env, self.params)?)?),
                Op::Let(k, e) => {
                    env.insert(k.clone(), e.eval(env, self.params)?);
                }
                Op::If(test, yes, no) => {
                    let branch = if test.eval(env, self.params)?.boolean()? {
                        yes
                    } else {
                        no
                    };
                    self.run(branch, &mut env.clone(), slot, depth, out)?;
                }
                Op::Each(items, key, body) => {
                    let Value::List(items) = items.eval(env, self.params)? else {
                        return Err("Expected list in {#each}".into());
                    };
                    for item in items {
                        let mut local = env.clone();
                        local.insert(key.clone(), item);
                        self.run(body, &mut local, slot, depth, out)?;
                    }
                }
                Op::Component(name, props, children) => {
                    let mut inner = String::new();
                    self.run(children, &mut env.clone(), slot, depth, &mut inner)?;
                    let props = props
                        .iter()
                        .map(|(k, e)| Ok((k.clone(), e.eval(env, self.params)?)))
                        .collect::<Result<_>>()?;
                    out.push_str(&self.template(name, props, &inner, depth + 1)?);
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
