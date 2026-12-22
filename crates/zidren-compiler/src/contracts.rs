//! Optional, project-local checks. Only reject mismatches we can establish
//! without executing user code or guessing the shape of arbitrary JSON.
use super::{Bindings, Expr, Value};
use anyhow::{Result, bail, ensure};
use std::collections::BTreeMap;
use std::sync::Arc;
use syn::{File, FnArg, Item, ItemFn, Pat, ReturnType, Type, Visibility};

fn function<'a>(file: &'a File, name: &str) -> Option<&'a ItemFn> {
    file.items.iter().find_map(|item| match item {
        Item::Fn(f) if f.sig.ident == name && !matches!(f.vis, Visibility::Inherited) => Some(f),
        _ => None,
    })
}

/// The generated POST adapter and the template checker must use identical keys.
pub fn server_arguments(file: &File) -> Result<Option<Vec<(String, &Type)>>> {
    let Some(f) = function(file, "call") else {
        return Ok(None);
    };
    ensure!(
        function(file, "post").is_none(),
        "Choose either pub fn call or pub fn post"
    );
    ensure!(!f.sig.inputs.is_empty(), "call requires a Context argument");
    let mut args = Vec::new();
    for arg in f.sig.inputs.iter().skip(1) {
        let FnArg::Typed(field) = arg else {
            bail!("Expected named server arguments")
        };
        let Pat::Ident(name) = field.pat.as_ref() else {
            bail!("Expected named server arguments")
        };
        args.push((name.ident.to_string(), field.ty.as_ref()));
    }
    Ok(Some(args))
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) enum Shape {
    #[default]
    Unknown,
    Text,
    Integer,
    Number,
    Boolean,
    List(Box<Shape>),
    Record(Arc<BTreeMap<String, Shape>>),
}

impl Shape {
    fn openapi(&self) -> serde_json::Value {
        use serde_json::json;
        match self {
            Self::Unknown => json!({}),
            Self::List(item) => json!({"type":"array","items":item.openapi()}),
            Self::Record(fields) => {
                json!({"type":"object","properties":fields.iter().map(|(key,value)|(key,value.openapi())).collect::<BTreeMap<_,_>>()})
            }
            Self::Text => json!({"type":"string"}),
            Self::Boolean => json!({"type":"boolean"}),
            Self::Integer => json!({"type":"integer"}),
            Self::Number => json!({"type":"number"}),
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Unknown => "unknown",
            Self::Text => "String",
            Self::Integer => "integer",
            Self::Number => "number",
            Self::Boolean => "bool",
            Self::List(item) => return format!("Vec<{}>", item.label()),
            Self::Record(_) => "object",
        }
        .into()
    }
    fn accepts(&self, actual: &Self) -> bool {
        match (self, actual) {
            (Self::Unknown, _) | (_, Self::Unknown) | (Self::Number, Self::Integer) => true,
            (Self::List(a), Self::List(b)) => a.accepts(b),
            (Self::Record(_), Self::Record(_)) => true,
            _ => self == actual,
        }
    }
    fn field(&self, name: &str) -> Result<Self, String> {
        match self {
            Self::Unknown => Ok(Self::Unknown),
            Self::Record(fields) => fields.get(name).cloned().ok_or_else(|| {
                let names = fields
                    .keys()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("Unknown response field '{name}'. Available fields: {names}")
            }),
            _ => Err(format!("Cannot read field '{name}' on {}", self.label())),
        }
    }
}

fn first_type(segment: &syn::PathSegment) -> Option<&Type> {
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return None;
    };
    args.args.iter().find_map(|arg| match arg {
        syn::GenericArgument::Type(t) => Some(t),
        _ => None,
    })
}

#[derive(Default)]
struct Schema {
    records: BTreeMap<String, Shape>,
    modules: BTreeMap<String, std::rc::Rc<File>>,
    scope: String,
}

// Index project-local modules only. Never load arbitrary #[path] targets
// or execute macros while analyzing a buffer in the editor.
fn imported(tree: &syn::UseTree, prefix: &str, key: &str) -> Option<String> {
    use syn::UseTree::*;
    match tree {
        Path(p) => imported(&p.tree, &format!("{prefix}{}::", p.ident), key),
        Group(g) => g.items.iter().find_map(|t| imported(t, prefix, key)),
        Name(n) if n.ident == key => Some(format!("{prefix}{}", n.ident)),
        Rename(n) if n.rename == key => Some(format!("{prefix}{}", n.ident)),
        _ => None,
    }
}

impl Schema {
    fn index(&mut self, scope: String, file: File, dir: &std::path::Path, depth: u8) {
        if depth > 16 || self.modules.len() > 512 {
            return;
        }
        for item in &file.items {
            let Item::Mod(m) = item else { continue };
            if m.attrs
                .iter()
                .any(|a| a.path().is_ident("path") || a.path().is_ident("cfg"))
            {
                continue;
            }
            let name = m.ident.to_string();
            let folder = dir.join(&name);
            let child = if let Some((_, items)) = &m.content {
                Some(File {
                    shebang: None,
                    attrs: vec![],
                    items: items.clone(),
                })
            } else {
                [dir.join(format!("{name}.rs")), folder.join("mod.rs")]
                    .iter()
                    .find_map(|p| {
                        std::fs::read_to_string(p)
                            .ok()
                            .and_then(|s| syn::parse_file(&s).ok())
                    })
            };
            if let Some(child) = child {
                self.index(format!("{scope}::{name}"), child, &folder, depth + 1)
            }
        }
        self.modules.insert(scope, std::rc::Rc::new(file));
    }

    fn lookup(&self, file: &File, path: &syn::Path) -> Option<(String, String)> {
        let mut names = path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>();
        let first = names.first()?;
        if let Some(full) = file.items.iter().find_map(|i| match i {
            Item::Use(u) => imported(&u.tree, "", first),
            _ => None,
        }) {
            names.splice(..1, full.split("::").map(str::to_owned));
        }
        let name = names.pop()?;
        let mut scope = self.scope.clone();
        for part in names {
            match part.as_str() {
                "crate" => scope.clear(),
                "self" => (),
                "super" => scope = scope.rsplit_once("::")?.0.to_owned(),
                _ => scope = format!("{scope}::{part}"),
            }
        }
        Some((scope, name))
    }

    fn output(&mut self, file: &File, handler: &ItemFn) -> Shape {
        if let ReturnType::Type(_, ty) = &handler.sig.output
            && let Type::Path(path) = ty.as_ref()
            && let Some(segment) = path.path.segments.last()
            && segment.ident == "Result"
            && let Some(result) = first_type(segment)
        {
            return self.shape(file, result, true);
        }
        Shape::Unknown
    }

    fn shape(&mut self, file: &File, ty: &Type, output: bool) -> Shape {
        if let Type::Reference(reference) = ty {
            return self.shape(file, &reference.elem, output);
        }
        let Type::Path(path) = ty else {
            return Shape::Unknown;
        };
        let Some(segment) = path.path.segments.last() else {
            return Shape::Unknown;
        };
        let name = segment.ident.to_string();
        match name.as_str() {
            "String" | "str" => Shape::Text,
            "bool" => Shape::Boolean,
            "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
            | "u128" | "usize" => Shape::Integer,
            "f32" | "f64" => Shape::Number,
            "Option" | "Vec" | "Box" => {
                let inner = first_type(segment)
                    .map(|t| self.shape(file, t, output))
                    .unwrap_or_default();
                if name == "Vec" {
                    Shape::List(Box::new(inner))
                } else {
                    inner
                }
            }
            _ if output => {
                let Some((scope, ident)) = self.lookup(file, &path.path) else {
                    return Shape::Unknown;
                };
                let name = format!("{scope}::{ident}");
                let module = self.modules.get(&scope).cloned();
                let file = match &module {
                    Some(m) => m.as_ref(),
                    None if scope == self.scope => file,
                    None => return Shape::Unknown,
                };
                if let Some(shape) = self.records.get(&name) {
                    return shape.clone();
                }
                let Some(record) = file.items.iter().find_map(|item| match item {
                    Item::Struct(s) if s.ident == ident => Some(s),
                    _ => None,
                }) else {
                    return Shape::Unknown;
                };
                // Mark recursion before following nested records.
                self.records.insert(name.clone(), Shape::Unknown);
                let previous = std::mem::replace(&mut self.scope, scope);
                let result = self.record(file, record).unwrap_or_default();
                self.scope = previous;
                self.records.insert(name, result.clone());
                result
            }
            _ => Shape::Unknown,
        }
    }

    fn record(&mut self, file: &File, record: &syn::ItemStruct) -> Option<Shape> {
        let syn::Fields::Named(fields) = &record.fields else {
            return None;
        };
        let mut derived = false;
        let mut camel = false;
        for attr in &record.attrs {
            if attr.path().is_ident("derive") {
                attr.parse_nested_meta(|meta| {
                    derived |= meta
                        .path
                        .segments
                        .last()
                        .is_some_and(|s| s.ident == "Serialize");
                    Ok(())
                })
                .ok()?;
            } else if attr.path().is_ident("serde") {
                attr.parse_nested_meta(|meta| {
                    if !meta.path.is_ident("rename_all") {
                        return Err(meta.error("dynamic serialization"));
                    }
                    match meta.value()?.parse::<syn::LitStr>()?.value().as_str() {
                        "camelCase" => camel = true,
                        "snake_case" => (),
                        _ => return Err(meta.error("other case")),
                    }
                    Ok(())
                })
                .ok()?;
            } else if attr.path().is_ident("cfg_attr") {
                return None;
            }
        }
        if !derived {
            return None;
        }
        let mut properties = BTreeMap::new();
        for field in &fields.named {
            let raw = field.ident.as_ref()?.to_string();
            let raw = raw.strip_prefix("r#").unwrap_or(&raw);
            let mut key = raw.to_owned();
            if camel {
                let mut upper = false;
                key.clear();
                for ch in raw.chars() {
                    if ch == '_' {
                        upper = true;
                        continue;
                    }
                    key.push(if upper { ch.to_ascii_uppercase() } else { ch });
                    upper = false;
                }
                key.get_mut(..1)?.make_ascii_lowercase();
            }
            let mut skip = false;
            for attr in &field.attrs {
                if attr.path().is_ident("cfg_attr") {
                    return None;
                }
                if !attr.path().is_ident("serde") {
                    continue;
                }
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("rename") {
                        key = meta.value()?.parse::<syn::LitStr>()?.value();
                    } else if meta.path.is_ident("skip") || meta.path.is_ident("skip_serializing") {
                        skip = true;
                    } else if meta.path.is_ident("skip_serializing_if") {
                        meta.value()?.parse::<syn::LitStr>()?;
                    } else {
                        return Err(meta.error("dynamic serialization"));
                    }
                    Ok(())
                })
                .ok()?;
            }
            if !skip {
                properties.insert(key, self.shape(file, &field.ty, true));
            }
        }
        Some(Shape::Record(Arc::new(properties)))
    }
}

struct Contract {
    inputs: Vec<(String, Shape)>,
    output: Shape,
}

#[derive(Default)]
pub struct Contracts {
    pub http_forms: bool,
    pub async_http: bool,
    pub requires_user: bool,
    routes: Vec<String>,
    pub operations: BTreeMap<String, serde_json::Value>,
    handlers: BTreeMap<String, Option<Contract>>,
    reads: BTreeMap<String, Shape>,
}

impl Contracts {
    /// Resolve a server binding for editor hints even while its call site is incomplete.
    pub fn server_parameters(&self, initializer: &str) -> Option<Vec<(String, String)>> {
        let literal = initializer
            .trim()
            .trim_end_matches(';')
            .strip_prefix("server(")?
            .strip_suffix(')')?;
        let path = syn::parse_str::<syn::LitStr>(literal).ok()?.value();
        let contract = self.resolve(&path).ok()??;
        Some(
            contract
                .inputs
                .iter()
                .map(|(key, ty)| (key.clone(), ty.label()))
                .collect(),
        )
    }

    pub fn insert(&mut self, route: &str, source: &str) -> Result<()> {
        self.register(route, syn::parse_file(source)?, Schema::default())
    }

    pub fn insert_project(
        &mut self,
        route: &str,
        source: &str,
        root: &std::path::Path,
        api: &std::path::Path,
    ) -> Result<()> {
        let file = syn::parse_file(source)?;
        let mut schema = Schema {
            scope: "::handler".into(),
            ..Default::default()
        };
        let app = root.join("app");
        if let Ok(shared) = std::fs::read_to_string(app.join("lib.rs"))
            && let Ok(shared) = syn::parse_file(&shared)
        {
            schema.index("::app".into(), shared, &app, 0);
        }
        if let Some(dir) = api.parent() {
            schema.index(schema.scope.clone(), file.clone(), dir, 0)
        }
        self.register(route, file, schema)
    }

    fn register(&mut self, route: &str, file: File, mut schema: Schema) -> Result<()> {
        use syn::visit::Visit;
        struct Guard(bool);
        impl<'ast> Visit<'ast> for Guard {
            fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
                self.0 |= call.method == "require_user" || call.method == "session_info";
                syn::visit::visit_expr_method_call(self, call);
            }
        }
        let mut guard = Guard(false);
        guard.visit_file(&file);
        let args = server_arguments(&file)?;
        use serde_json::json;
        let mut path = String::new();
        let mut parameters = Vec::new();
        for part in route.split('/').skip(1) {
            path.push('/');
            if let Some(name) = part.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                path.push_str(&format!("{{{name}}}"));
                parameters.push(
                    json!({"name":name,"in":"path","required":true,"schema":{"type":"string"}}),
                );
            } else {
                path.push_str(part);
            }
        }
        let mut operations = json!({});
        for method in ["get", "post", "put", "patch", "delete", "call", "webhook"] {
            let Some(handler) = function(&file, method) else {
                continue;
            };
            if handler.sig.asyncness.is_some()
                && let Some(FnArg::Typed(arg)) = handler.sig.inputs.first()
                && let Type::Reference(reference) = arg.ty.as_ref()
                && let Type::Path(ty) = reference.elem.as_ref()
                && ty
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == "HttpContext")
            {
                self.async_http = true;
                self.requires_user |= guard.0;
            }
            let output = schema.output(&file, handler).openapi();
            let mut op = json!({"parameters":parameters,"responses":{"200":{"description":"Success","content":{"application/json":{"schema":output}}}}});
            let input = if method == "call" {
                let fields = args.as_ref().unwrap();
                Some(json!({"type":"object","additionalProperties":false,
                  "required":fields.iter().map(|(k,_)|k).collect::<Vec<_>>(),
                  "properties":fields.iter().map(|(key,t)|(key,schema.shape(&file,t,false).openapi())).collect::<BTreeMap<_,_>>() }))
            } else if matches!(method, "post" | "put" | "patch")
                && let Some(FnArg::Typed(arg)) = handler.sig.inputs.iter().nth(1)
            {
                Some(schema.shape(&file, &arg.ty, true).openapi())
            } else {
                None
            };
            if let Some(body) = input {
                op["requestBody"] =
                    json!({"required":true,"content":{"application/json":{"schema":body}}});
            }
            operations[if matches!(method, "call" | "webhook") {
                "post"
            } else {
                method
            }] = op;
        }
        self.operations.insert(path, operations);
        if let Some(get) = function(&file, "get") {
            let output = schema.output(&file, get);
            if output != Shape::Unknown {
                self.reads.insert(route.into(), output);
            }
        }
        let contract = if let Some(args) = args {
            let inputs = args
                .into_iter()
                .map(|(key, t)| (key, schema.shape(&file, t, false)))
                .collect();
            let output = schema.output(&file, function(&file, "call").unwrap());
            Some(Contract { inputs, output })
        } else if function(&file, "post").is_some() {
            None // Ordinary JSON POST handlers have no named argument contract.
        } else {
            // A GET-only route must still participate in route precedence.
            self.add_route(route);
            return Ok(());
        };
        self.add_route(route);
        self.handlers.insert(route.into(), contract);
        Ok(())
    }

    fn add_route(&mut self, route: &str) {
        let key = zidren_router::priority(route);
        let at = self
            .routes
            .partition_point(|r| zidren_router::priority(r) < key);
        self.routes.insert(at, route.into());
    }

    fn resource(&self, path: &str) -> Option<&Shape> {
        // A placeholder in the query never changes which route handles the GET.
        let path = path.split('?').next()?;
        if self.reads.is_empty() {
            return None;
        }
        if path.contains('{') {
            // A static override can select a different output at runtime.
            let decoded = zidren_router::decode(path)?;
            let parts = decoded.split('/').collect::<Vec<_>>();
            let mut candidates = self.routes.iter().filter(|route| {
                route.split('/').count() == parts.len()
                    && route.split('/').zip(&parts).all(|(key, value)| {
                        key.starts_with('[') || value.contains('{') || key == *value
                    })
            });
            let route = candidates.next()?;
            if candidates.next().is_some()
                || route
                    .split('/')
                    .zip(parts)
                    .any(|(key, value)| value.contains('{') && !key.starts_with('['))
            {
                return None;
            }
            return self.reads.get(route);
        }
        let (route, _) = zidren_router::resolve(&self.routes, &zidren_router::decode(path)?)?;
        self.reads.get(route)
    }

    fn resolve(&self, path: &str) -> Result<Option<&Contract>, String> {
        // Frontend-only projects can use a separate same-origin API.
        if self.routes.is_empty() {
            return Ok(None);
        }
        let decoded = zidren_router::decode(path.split('?').next().unwrap())
            .ok_or_else(|| format!("Invalid server path '{path}'"))?;
        let Some((route, _)) = zidren_router::resolve(&self.routes, &decoded) else {
            return Err(format!(
                "No API route for server('{path}'). Add an api.rs with pub fn call or post"
            ));
        };
        self.handlers
            .get(route)
            .map(Option::as_ref)
            .ok_or_else(|| format!("API route '{route}' needs pub fn call or post for server()"))
    }
}

#[derive(Default)]
pub(super) struct Types<'a> {
    pub contracts: Option<&'a Contracts>,
    calls: BTreeMap<String, (&'a Contract, String)>,
    has_requests: bool,
    vars: BTreeMap<String, Shape>,
}

impl Types<'_> {
    pub fn has_requests(&self) -> bool {
        self.has_requests
    }

    fn request(&mut self, name: &str, output: Shape) {
        self.has_requests = true;
        self.vars.insert(
            name.into(),
            Shape::Record(Arc::new(BTreeMap::from([
                ("data".into(), output),
                ("loading".into(), Shape::Boolean),
                ("error".into(), Shape::Text),
                ("status".into(), Shape::Integer),
            ]))),
        );
    }

    pub fn resource(&mut self, name: &str, path: &str) {
        if let Some(output) = self.contracts.and_then(|c| c.resource(path)) {
            self.request(name, output.clone());
        }
    }

    pub fn server(&mut self, name: &str, path: &str) -> Result<(), String> {
        if let Some(contracts) = self.contracts
            && let Some(target) = contracts.resolve(path)?
        {
            self.calls.insert(name.into(), (target, path.into()));
            self.request(name, target.output.clone());
        }
        Ok(())
    }

    pub fn check_call(&self, name: &str, args: &Bindings) -> Result<(), String> {
        let Some((contract, path)) = self.calls.get(name) else {
            return Ok(());
        };
        let inputs = &contract.inputs;
        if args.len() != inputs.len()
            || args
                .iter()
                .any(|(key, _)| !inputs.iter().any(|(k, _)| k == key))
        {
            let expected = inputs
                .iter()
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(format!(
                "Wrong arguments for {path}. Expected {name}.call({expected})"
            ));
        }
        for (key, expected) in inputs {
            if let Some(actual) = self.vars.get(key)
                && !expected.accepts(actual)
            {
                return Err(format!(
                    "Argument '{key}' for {path} expects {}, found {}",
                    expected.label(),
                    actual.label()
                ));
            }
        }
        Ok(())
    }

    pub fn awaited(&mut self, request: &str, branch: &str, name: &str) {
        if let Some(Shape::Record(state)) = self.vars.get(request) {
            let shape = match branch {
                "then" => state["data"].clone(),
                "catch" => Shape::Record(Arc::new(BTreeMap::from([
                    ("message".into(), Shape::Text),
                    ("status".into(), Shape::Integer),
                ]))),
                _ => return,
            };
            self.vars.insert(name.into(), shape);
        }
    }

    pub fn each(&mut self, name: &str, list: &Expr) -> Result<(), String> {
        if self.has_requests()
            && let Shape::List(inner) = self.infer(list)?
        {
            self.vars.insert(name.into(), *inner);
        }
        Ok(())
    }

    pub fn index(&mut self, name: &str) {
        self.vars.insert(name.into(), Shape::Integer);
    }
    pub fn remove(&mut self, name: &str) {
        self.vars.remove(name);
    }
    pub fn declare(&mut self, name: &str, value: &Expr) {
        if self.has_requests || self.contracts.is_some_and(|c| !c.handlers.is_empty()) {
            self.vars
                .insert(name.into(), self.infer(value).unwrap_or_default());
        }
    }

    pub fn infer(&self, expr: &Expr) -> Result<Shape, String> {
        use Shape::*;
        Ok(match expr {
            Expr::Lit(Value::Text(_))
            | Expr::Translate(_)
            | Expr::Param(_)
            | Expr::Query(_, false) => Text,
            Expr::Lit(Value::Bool(_)) => Boolean,
            Expr::Lit(Value::Num(_)) => Integer,
            Expr::Query(_, true) => List(Box::new(Text)),
            Expr::Var(k) => self.vars.get(k).cloned().unwrap_or_default(),
            Expr::Field(base, key) => self.infer(base)?.field(key)?,
            Expr::If(test, yes, no) => {
                self.infer(test)?;
                let a = self.infer(yes)?;
                let b = self.infer(no)?;
                if a == b { a } else { Unknown }
            }
            Expr::Not(x) => {
                self.infer(x)?;
                Boolean
            }
            Expr::Bin(op, left, right) => {
                let a = self.infer(left)?;
                let b = self.infer(right)?;
                match op.as_str() {
                    "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => Boolean,
                    "+" if a == Text || b == Text => Text,
                    _ if a == Integer && b == Integer => Integer,
                    _ => Unknown,
                }
            }
            Expr::TextMethod(method, base, arg) => {
                let receiver = self.infer(base)?;
                if let Some(arg) = arg {
                    self.infer(arg)?;
                }
                match *method {
                    "trim" | "to_lowercase" | "to_uppercase" | "join" => Text,
                    "is_empty" | "contains" | "starts_with" | "ends_with" => Boolean,
                    "len" | "epoch_days" => Integer,
                    "split" => List(Box::new(Text)),
                    "push" | "remove" | "reverse" | "clear" | "sort_by" | "filter_rows" => receiver,
                    _ => Unknown,
                }
            }
            Expr::Array(items) => {
                let values = items
                    .iter()
                    .map(|x| self.infer(x))
                    .collect::<Result<Vec<_>, _>>()?;
                let item = values
                    .first()
                    .filter(|first| values.iter().all(|v| v == *first))
                    .cloned()
                    .unwrap_or_default();
                List(Box::new(item))
            }
            _ => Unknown,
        })
    }
}

/// Complete the same scoped record fields that the compiler validates. Stop
/// parsing at the cursor so an incomplete member access still has its locals.
pub fn response_fields(
    file: &str,
    source: &str,
    signatures: &super::Signatures,
    contracts: &Contracts,
    at: usize,
) -> Option<Vec<(String, String)>> {
    let before = source.get(..at)?.strip_suffix('.')?;
    let chain = before
        .rsplit(|c: char| c != '.' && c != '_' && !c.is_alphanumeric())
        .next()?;
    let mut names = chain.split('.');
    let mut parser = super::Parser::new(file, &source[..at], signatures, String::new());
    parser.types.contracts = Some(contracts);
    if parser.script().is_ok() {
        let _ = parser.nodes(0, true);
    }
    let first = names.next()?;
    if parser.requests.contains_key(first) && names.clone().next().is_none() {
        return None; // Include methods via normal request completion.
    }
    let mut shape = parser.types.vars.get(first)?;
    for name in names {
        let Shape::Record(fields) = shape else {
            return None;
        };
        shape = fields.get(name)?;
    }
    let Shape::Record(fields) = shape else {
        return None;
    };
    Some(fields.iter().map(|(k, v)| (k.clone(), v.label())).collect())
}
