use super::*;
use serde_json::{Value as Json, json};
use std::fmt::Write;

#[derive(Default, Clone)]
pub(super) struct Scope {
    pub context: BTreeMap<String, (Value, Option<usize>)>,
    pub values: Env,
    pub refs: BTreeMap<String, usize>,
}

/// Actions exchange markup and data instructions, never executable response code.
#[derive(Default, Clone)]
pub struct Fragment {
    pub mode: RenderMode,
    pub lang: Option<String>,
    pub title: Option<String>,
    pub description: Option<String>,
    pub markdown: Option<String>,
    pub canonical: Option<String>,
    pub image: Option<String>,
    pub og_type: Option<String>,
    pub social: BTreeMap<String, String>,
    pub scripts: Vec<(String, Option<String>, bool)>,
    pub html: String,
    pub program: Vec<Json>,
    pub(super) actions: bool,
}

impl Fragment {
    pub fn plain(html: &str) -> Self {
        Self {
            html: html.to_owned(),
            ..Self::default()
        }
    }

    pub fn metadata(&self, fallback: &str) -> String {
        let mut html = format!(
            "<title>{}</title>",
            escape(self.title.as_deref().unwrap_or(fallback))
        );
        if let Some(text) = &self.description {
            write!(
                html,
                r#"<meta name="description" content="{}">"#,
                escape(text)
            )
            .unwrap();
        }
        if let Some(url) = &self.canonical {
            write!(html, r#"<link rel="canonical" href="{}">"#, escape(url)).unwrap();
        }
        for (key, value) in &self.social {
            let attr = if key.starts_with("og:") {
                "property"
            } else {
                "name"
            };
            write!(
                html,
                r#"<meta {attr}="{}" content="{}">"#,
                escape(key),
                escape(value)
            )
            .unwrap();
        }
        if let Some(path) = &self.markdown {
            write!(
                html,
                r#"<link rel="alternate" type="text/markdown" href="{}">"#,
                escape(path)
            )
            .unwrap();
        }
        html
    }

    pub fn payload(&self, fallback: &str) -> Json {
        json!({
            "lang": self.lang.as_deref().unwrap_or("en"),
            "html": self.html, "program": self.program,
            "title": self.title.as_deref().unwrap_or(fallback),
            "description": self.description, "markdown": self.markdown,
            "canonical": self.canonical, "social": self.social,
        })
    }

    pub fn document(self, runtime: Option<&str>, actions_runtime: Option<&str>) -> String {
        self.page(runtime, actions_runtime, false)
    }

    pub fn page(
        self,
        runtime: Option<&str>,
        actions_runtime: Option<&str>,
        navigation: bool,
    ) -> String {
        self.render_page(runtime, actions_runtime, navigation, None)
    }

    pub fn development(self, navigation: bool, revision: u128) -> String {
        self.render_page(None, None, navigation, Some(revision))
    }

    fn render_page(
        mut self,
        runtime: Option<&str>,
        actions_runtime: Option<&str>,
        navigation: bool,
        revision: Option<u128>,
    ) -> String {
        let client = self.mode == RenderMode::Client;
        let scripts = if client {
            std::mem::take(&mut self.scripts)
        } else {
            Vec::new()
        };
        for (src, kind, defer) in &self.scripts {
            write!(self.html, r#"<script src="{}""#, escape(src)).unwrap();
            if let Some(kind) = kind {
                write!(self.html, r#" type="{}""#, escape(kind)).unwrap();
            }
            if *defer {
                self.html.push_str(" defer");
            }
            self.html.push_str("></script>");
        }
        if self.mode == RenderMode::Server {
            return self.html;
        }
        if revision.is_some() || navigation || self.actions || !self.program.is_empty() {
            let entry = if client { "start" } else { "mount" };
            let mut args = serde_json::to_string(&self.program)
                .unwrap()
                .replace('<', "\\u003c");
            if client {
                write!(
                    args,
                    ",{}",
                    serde_json::to_string(&scripts)
                        .unwrap()
                        .replace('<', "\\u003c")
                )
                .unwrap();
            }
            let asset = if self.actions && !navigation {
                actions_runtime
            } else {
                runtime
            };
            if let Some(path) = asset {
                let url = serde_json::to_string(path).unwrap().replace('<', "\\u003c");
                write!(
                    self.html,
                    r#"<script type="module">import{{{entry} as m}}from{url};m({args})</script>"#
                )
                .unwrap();
            } else {
                self.html.push_str("<script type=\"module\">\n");
                let bindings = include_str!("bindings.js");
                if revision.is_some() {
                    self.html.push_str(
                        &bindings
                            .replace(
                                "/* dev:mount */",
                                "inspectMount(program,get,set,flush,change);",
                            )
                            .replace("/* dev:row */", "inspectRow(row);"),
                    );
                } else {
                    self.html.push_str(bindings);
                }
                if self.actions || navigation || revision.is_some() {
                    self.html.push_str(include_str!("actions.js"));
                }
                if navigation {
                    self.html.push_str(include_str!("navigation.js"));
                }
                writeln!(self.html, "\n{entry}({args});").unwrap();
                if let Some(version) = revision {
                    self.html.push_str(include_str!("dev.js"));
                    writeln!(self.html, "\nwatchDev(\"{version}\",{navigation});").unwrap();
                }
                self.html.push_str("</script>");
            }
        }
        self.html
    }
}

#[derive(Default, Clone)]
pub(super) struct Client {
    pub stores: BTreeMap<String, (Value, Option<usize>)>,
    pub inspect: bool,
    pub prototype: bool,
    pub fragment: Fragment,
    pub selection: Option<BTreeSet<String>>,
    targets: Vec<usize>,
    occurrences: BTreeMap<String, usize>,
    pub row: String,
}

pub(super) fn literal(v: &Value) -> Result<Json> {
    match v {
        Value::Object(_) => Err("Pass a scalar field to the interactive component".into()),
        Value::Text(s) => Ok(json!(s)),
        Value::Bool(b) => Ok(json!(b)),
        Value::Num(n) if n.unsigned_abs() <= 9_007_199_254_740_991 => Ok(json!(n)),
        Value::Num(_) => Err("Reactive integer exceeds JavaScript's safe range".into()),
        Value::List(items) => Ok(Json::Array(
            items.iter().map(literal).collect::<Result<_>>()?,
        )),
    }
}

impl Expr {
    pub(super) fn reactive(&self, scope: &Scope) -> bool {
        match self {
            Self::Var(k) => scope.refs.contains_key(k),
            Self::Bin(_, a, b) => a.reactive(scope) || b.reactive(scope),
            Self::If(test, yes, no) => {
                test.reactive(scope) || yes.reactive(scope) || no.reactive(scope)
            }
            Self::Not(a) | Self::Await(a, _) | Self::Field(a, _) => a.reactive(scope),
            Self::Classes(base, flags) => {
                base.reactive(scope) || flags.iter().any(|(_, test)| test.reactive(scope))
            }
            Self::TextMethod(_, receiver, arg) => {
                receiver.reactive(scope) || arg.as_ref().is_some_and(|a| a.reactive(scope))
            }
            Self::Array(list) => list.iter().any(|e| e.reactive(scope)),
            _ => false,
        }
    }

    pub(super) fn instruction(&self, scope: &Scope, request: Request<'_>) -> Result<Json> {
        let lower = |e: &Expr| e.instruction(scope, request);
        Ok(match self {
            Self::Var(k) if scope.refs.contains_key(k) => json!(["ref", scope.refs[k]]),
            Self::Field(base, key) if base.reactive(scope) => json!(["field", lower(base)?, key]),
            Self::Await(source, branch) => json!(["await", lower(source)?, branch]),
            Self::Invoke(op, args) => {
                let mut fields = Vec::new();
                for (key, value) in args {
                    fields.push(json!([key, lower(value)?]));
                }
                json!(["invoke", op, fields])
            }
            Self::Bin(op, a, b) => json!([op, lower(a)?, lower(b)?]),
            Self::If(test, yes, no) => {
                if test.reactive(scope) {
                    json!(["if", lower(test)?, [lower(yes)?, lower(no)?]])
                } else if test.evaluate(&scope.values, request)?.boolean()? {
                    lower(yes)?
                } else {
                    lower(no)?
                }
            }
            Self::Not(a) => json!(["!", lower(a)?]),
            Self::Classes(base, flags) => {
                let mut toggles = Vec::new();
                for (name, test) in flags {
                    // Resolve server-only checks here so their inputs stay on the server.
                    let condition = if test.reactive(scope) {
                        lower(test)?
                    } else if test.evaluate(&scope.values, request)?.boolean()? {
                        json!(["lit", true])
                    } else {
                        continue;
                    };
                    toggles.push(json!([name, condition]));
                }
                json!(["classes", lower(base)?, toggles])
            }
            // Fold static transformations once, even inside a reactive row filter.
            Self::TextMethod(name, receiver, arg) if self.reactive(scope) => match arg {
                Some(arg) => json!([name, lower(receiver)?, lower(arg)?]),
                None => json!([name, lower(receiver)?]),
            },
            Self::Array(items) => {
                json!(["list", items.iter().map(lower).collect::<Result<Vec<_>>>()?])
            }
            _ => json!(["lit", literal(&self.evaluate(&scope.values, request)?)?]),
        })
    }
}

impl Client {
    pub fn push(&mut self, op: Json) -> usize {
        let id = self.fragment.program.len();
        self.fragment.program.push(op);
        id
    }
    pub fn instance(&mut self, template: &str, name: &str) -> String {
        let prefix = format!("{}{template}:{name}", self.row);
        let count = self.occurrences.entry(prefix.clone()).or_default();
        *count += 1;
        format!("{prefix}:{count}")
    }
    pub fn state(&mut self, template: &str, name: &str, value: &Value) -> Result<usize> {
        if self.prototype {
            return Ok(self.push(json!(["local", null, literal(value)?])));
        }
        let key = self.instance(template, name);
        Ok(self.push(json!(["state", key, literal(value)?])))
    }
    pub fn row_attribute(&self, out: &mut String) {
        if !self.row.is_empty() && self.fragment.mode != RenderMode::Server {
            out.push_str(" data-zidren-key=\"");
            out.push_str(&escape(&self.row));
            out.push('"');
        }
    }
    pub fn derive(&mut self, expr: &Expr, scope: &Scope, request: Request<'_>) -> Result<usize> {
        Ok(self.push(json!(["derive", expr.instruction(scope, request)?])))
    }
    pub fn local(&mut self) -> usize {
        self.push(json!(["local"]))
    }
    pub fn target(&mut self, op: Json) {
        let id = self.push(op);
        self.targets.push(id);
    }
    // Multiple attributes, handlers and bindings can share the same element.
    pub fn close_tag(&mut self, html: &mut String) {
        if !self.targets.is_empty() {
            html.push_str(" data-zidren-b=\"");
            for (index, id) in self.targets.drain(..).enumerate() {
                if index > 0 {
                    html.push(' ');
                }
                write!(html, "{id}").unwrap();
            }
            html.push('"');
        }
        html.push('>');
    }
    pub fn watch(
        &mut self,
        attr: &str,
        expr: &Expr,
        scope: &Scope,
        request: Request<'_>,
    ) -> Result<()> {
        self.target(json!(["watch", attr, expr.instruction(scope, request)?]));
        Ok(())
    }
    pub fn event(
        &mut self,
        event: &str,
        body: &Bindings,
        scope: &Scope,
        request: Request<'_>,
    ) -> Result<()> {
        let mut assignments = vec![];
        for (k, v) in body {
            let instruction = match v {
                Expr::Var(name) if name.starts_with("$event.") => {
                    if !matches!(
                        event.split('|').next(),
                        Some("click" | "dblclick" | "contextmenu")
                    ) {
                        return Err("Pointer coordinates require a mouse event".into());
                    }
                    json!(["pointer", name])
                }
                _ => v.instruction(scope, request)?,
            };
            assignments.push(json!([scope.refs[k], instruction]));
        }
        if matches!(event, "effect" | "on_mount" | "on_destroy") {
            if self.prototype {
                return Err("Declare lifecycle hooks outside a reactive list".into());
            }
            self.push(json!(["hook", event, assignments]));
        } else {
            self.target(json!(["event", event, assignments]));
        }
        Ok(())
    }
    pub fn group(
        &mut self,
        key: &str,
        option: &Expr,
        scope: &Scope,
        request: Request<'_>,
    ) -> Result<()> {
        self.target(json!([
            "group",
            scope.refs[key],
            option.instruction(scope, request)?
        ]));
        Ok(())
    }
    pub fn bind(&mut self, attr: &str, key: &str, scope: &Scope) -> Result<()> {
        if !matches!(
            (&scope.values[key], attr),
            (Value::Bool(_), "checked" | "indeterminate" | "open")
                | (Value::Num(_) | Value::Text(_), "value")
                | (Value::List(_), "selectedOptions")
                | (Value::Num(_), "drag")
        ) {
            return Err(format!("Invalid binding bind:{attr} on {key}"));
        }
        self.target(json!(["bind", attr, scope.refs[key]]));
        Ok(())
    }
}
