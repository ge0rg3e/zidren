// Emit only compiler-owned constructors. All application strings are
// escaped as Rust string literals, including text containing quotes.
use zidren_runtime::{Expr, Op, Prop, Value};

fn string(s: &str) -> String {
    format!("{s:?}.into()")
}
fn expr(e: &Expr) -> String {
    match e {
        Expr::Await(source, branch) => {
            format!("Expr::Await(Box::new({}),{branch:?})", expr(source))
        }
        Expr::Invoke(name, args) => {
            format!("Expr::Invoke({},vec![{}])", string(name), bindings(args))
        }
        Expr::Lit(Value::Text(t)) => format!("Expr::Lit(Value::Text({}))", string(t)),
        Expr::Lit(Value::Bool(b)) => format!("Expr::Lit(Value::Bool({b}))"),
        Expr::Lit(Value::Num(n)) => format!("Expr::Lit(Value::Num({n}))"),
        Expr::Field(e, k) => format!("Expr::Field(Box::new({}),{})", expr(e), string(k)),
        Expr::Lit(Value::Object(_)) | Expr::Lit(Value::List(_)) => {
            unreachable!("Lists compile to Expr::Array")
        }
        Expr::Translate(s) => format!("Expr::Translate({})", string(s)),
        Expr::Param(s) => format!("Expr::Param({})", string(s)),
        Expr::Query(s, all) => format!("Expr::Query({},{all})", string(s)),
        Expr::Var(s) => format!("Expr::Var({})", string(s)),
        Expr::If(test, yes, no) => format!(
            "Expr::If(Box::new({}),Box::new({}),Box::new({}))",
            expr(test),
            expr(yes),
            expr(no)
        ),
        Expr::Not(x) => format!("Expr::Not(Box::new({}))", expr(x)),
        Expr::Classes(base, flags) => format!(
            "Expr::Classes(Box::new({}),vec![{}])",
            expr(base),
            bindings(flags)
        ),
        Expr::TextMethod(name, receiver, arg) => format!(
            "Expr::TextMethod({name:?},Box::new({}),{})",
            expr(receiver),
            arg.as_ref()
                .map_or_else(|| "None".into(), |a| format!("Some(Box::new({}))", expr(a)))
        ),
        Expr::Bin(op, a, b) => format!(
            "Expr::Bin({},Box::new({}),Box::new({}))",
            string(op),
            expr(a),
            expr(b)
        ),
        Expr::Array(items) => format!(
            "Expr::Array(vec![{}])",
            items.iter().map(expr).collect::<Vec<_>>().join(",")
        ),
    }
}
fn bindings(attrs: &[(String, Expr)]) -> String {
    attrs
        .iter()
        .map(|(key, value)| format!("({},{})", string(key), expr(value)))
        .collect::<Vec<_>>()
        .join(",")
}
pub fn emit(ops: &[Op]) -> String {
    block(ops, 0)
}

// Only collapse indentation between nodes. Attribute values, text, dynamic
// content and whitespace-sensitive elements keep their original bytes.
fn block(ops: &[Op], mut preserve: usize) -> String {
    if ops.is_empty() {
        return "Vec::new()".into();
    }
    // A single large vec! initializer produces a quadratic number of
    // partial-drop paths in optimized Rust. Build each block separately.
    let mut result = format!(
        "{{#[inline(never)] fn block()->Vec<Op>{{\nlet mut ops=Vec::with_capacity({});\n",
        ops.len()
    );
    // Large, syntax-highlighted documentation pages can have thousands of
    // constructors. Bound each stack frame, keeping whitespace state across chunks.
    const CHUNK: usize = 128;
    for (index, op) in ops.iter().enumerate() {
        if ops.len() > CHUNK && index.is_multiple_of(CHUNK) {
            result.push_str("{#[inline(never)] fn append(ops: &mut Vec<Op>){\n");
        }
        let code = match op {
            Op::Slot(name, fallback) => {
                format!("Op::Slot({},{})", string(name), block(fallback, preserve))
            }
            Op::RowKey => "Op::RowKey".into(),
            Op::Head(fields) => format!("Op::Head(vec![{}])", bindings(fields)),
            Op::Script(src, kind, defer) => {
                let kind = kind
                    .as_ref()
                    .map_or_else(|| "None".into(), |s| format!("Some({})", string(s)));
                format!("Op::Script({},{kind},{defer})", string(src))
            }
            Op::Html(t) => {
                let tag = t
                    .split([' ', '>'])
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                match tag.as_str() {
                    "<pre" | "<textarea" | "<code" | "<svg" | "<math" => preserve += 1,
                    "</pre" | "</textarea" | "</code" | "</svg" | "</math" => {
                        preserve = preserve.saturating_sub(1)
                    }
                    _ => {}
                }
                let indent =
                    preserve == 0 && t.contains('\n') && t.bytes().all(|c| c.is_ascii_whitespace());
                format!("Op::Html({})", string(if indent { " " } else { t }))
            }
            Op::Print(e) => format!("Op::Print({})", expr(e)),
            Op::Attr(k, e) => format!("Op::Attr({},{})", string(k), expr(e)),
            Op::State(k, e) => format!("Op::State({},{})", string(k), expr(e)),
            Op::Poll(k, interval) => format!("Op::Poll({},{interval})", string(k)),
            Op::Live(k, path, socket) => {
                format!("Op::Live({},{},{socket})", string(k), string(path))
            }
            Op::Http(k) => format!("Op::Http({})", string(k)),
            Op::ReactiveResource(k, path, inputs, ttl, debounce) => format!(
                "Op::ReactiveResource({},{},vec![{}],{ttl},{debounce})",
                string(k),
                string(path),
                inputs.iter().map(expr).collect::<Vec<_>>().join(",")
            ),
            Op::Resource(k, path, write, ttl) => {
                format!("Op::Resource({},{},{write},{ttl})", string(k), string(path))
            }
            Op::Shared(k, name, context, initial) => format!(
                "Op::Shared({},{},{context},{})",
                string(k),
                string(name),
                initial
                    .as_ref()
                    .map_or_else(|| "None".into(), |e| format!("Some({})", expr(e)))
            ),
            Op::Hook(name, body) => format!("Op::Hook({},vec![{}])", string(name), bindings(body)),
            Op::CopyTarget(id) => format!("Op::CopyTarget({})", string(id)),
            Op::FocusGroup(group) => format!("Op::FocusGroup({})", string(group)),
            Op::Event(k, handler) => {
                format!("Op::Event({},vec![{}])", string(k), bindings(handler))
            }
            Op::Bind(k, v) => format!("Op::Bind({},{})", string(k), string(v)),
            Op::Textarea(k) => format!("Op::Textarea({})", string(k)),
            Op::Selected(e) => format!("Op::Selected({})", expr(e)),
            Op::Select {
                key,
                multiple,
                body,
            } => format!(
                "Op::Select{{key:{},multiple:{multiple},body:{}}}",
                string(key),
                block(body, preserve)
            ),
            Op::Group {
                key,
                option,
                multiple,
            } => format!(
                "Op::Group{{key:{},option:{},multiple:{multiple}}}",
                string(key),
                expr(option)
            ),
            Op::Let(k, e) => format!("Op::Let({},{})", string(k), expr(e)),
            Op::DefaultProp(k, e) => format!("Op::DefaultProp({},{})", string(k), expr(e)),
            Op::MutableProp(k, default) => {
                let value = default
                    .as_ref()
                    .map_or_else(|| "None".into(), |e| format!("Some({})", expr(e)));
                format!("Op::MutableProp({},{value})", string(k))
            }
            Op::Boundary(body, fallback) => format!(
                "Op::Boundary({},{})",
                block(body, preserve),
                block(fallback, preserve)
            ),
            Op::If(e, t, f) => format!(
                "Op::If({},{},{})",
                expr(e),
                block(t, preserve),
                block(f, preserve)
            ),
            Op::Each {
                list,
                name,
                index,
                key,
                body,
                empty,
            } => {
                let index = index
                    .as_ref()
                    .map_or_else(|| "None".into(), |i| format!("Some({})", string(i)));
                let key = key.as_ref().map_or_else(
                    || "None".into(),
                    |(site, k)| format!("Some(({site},{}))", expr(k)),
                );
                format!(
                    "Op::Each{{list:{},name:{},index:{index},key:{key},body:{},empty:{}}}",
                    expr(list),
                    string(name),
                    block(body, preserve),
                    block(empty, preserve)
                )
            }
            Op::Component(k, attrs, children) => {
                let args = attrs
                    .iter()
                    .map(|(key, prop)| {
                        let value = match prop {
                            Prop::Read(e) => format!("Read({})", expr(e)),
                            Prop::Initial(e) => format!("Initial({})", expr(e)),
                            Prop::Bind(name) => format!("Bind({})", string(name)),
                        };
                        format!("({},zidren_runtime::Prop::{value})", string(key))
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                let slots = children
                    .iter()
                    .map(|(name, body)| format!("({},{})", string(name), block(body, preserve)))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("Op::Component({},vec![{args}],vec![{slots}])", string(k))
            }
        };
        result.push_str("ops.push(");
        result.push_str(&code);
        result.push_str(");\n");
        if ops.len() > CHUNK && ((index + 1).is_multiple_of(CHUNK) || index + 1 == ops.len()) {
            result.push_str("} append(&mut ops);}\n");
        }
    }
    result.push_str("ops\n} block()}");
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_templates_keep_preformatted_text_across_chunk_boundaries() {
        let mut ops = (0..127).map(|_| Op::Html("a".into())).collect::<Vec<_>>();
        ops.push(Op::Html("<pre>".into()));
        ops.push(Op::Html("\n  ".into()));
        ops.push(Op::Html("</pre>".into()));
        let generated = emit(&ops);
        assert_eq!(generated.matches("fn append(").count(), 2);
        assert_eq!(generated.matches("ops.push(").count(), ops.len());
        assert!(generated.contains(r#"Op::Html("\n  ".into())"#));
        syn::parse_str::<syn::Expr>(&generated).unwrap();
    }
}
