// Emit only compiler-owned constructors. All application strings are
// escaped as Rust string literals, including text containing quotes.
use zidren_runtime::{Expr, Op, Value};

fn string(s: &str) -> String {
    format!("{s:?}.into()")
}
fn expr(e: &Expr) -> String {
    match e {
        Expr::Lit(Value::Text(t)) => format!("Expr::Lit(Value::Text({}))", string(t)),
        Expr::Lit(Value::Bool(b)) => format!("Expr::Lit(Value::Bool({b}))"),
        Expr::Lit(Value::Num(n)) => format!("Expr::Lit(Value::Num({n}))"),
        Expr::Field(e, k) => format!("Expr::Field(Box::new({}),{})", expr(e), string(k)),
        Expr::Lit(Value::Object(_)) | Expr::Lit(Value::List(_)) => {
            unreachable!("Lists compile to Expr::Array")
        }
        Expr::Param(s) => format!("Expr::Param({})", string(s)),
        Expr::Var(s) => format!("Expr::Var({})", string(s)),
        Expr::Not(x) => format!("Expr::Not(Box::new({}))", expr(x)),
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
    if ops.is_empty() {
        return "Vec::new()".into();
    }
    // A single large vec! initializer produces a quadratic number of
    // partial-drop paths in optimized Rust. Build each block separately.
    let mut result = format!(
        "{{#[inline(never)] fn block()->Vec<Op>{{\nlet mut ops=Vec::with_capacity({});\n",
        ops.len()
    );
    for op in ops {
        let code = match op {
            Op::Slot => "Op::Slot".into(),
            Op::Html(t) => format!("Op::Html({})", string(t)),
            Op::Print(e) => format!("Op::Print({})", expr(e)),
            Op::Attr(k, e) => format!("Op::Attr({},{})", string(k), expr(e)),
            Op::State(k, e) => format!("Op::State({},{})", string(k), expr(e)),
            Op::Event(k, handler) => {
                format!("Op::Event({},vec![{}])", string(k), bindings(handler))
            }
            Op::Bind(k, v) => format!("Op::Bind({},{})", string(k), string(v)),
            Op::Let(k, e) => format!("Op::Let({},{})", string(k), expr(e)),
            Op::If(e, t, f) => format!("Op::If({},{},{})", expr(e), emit(t), emit(f)),
            Op::Each(e, k, body) => format!("Op::Each({},{},{})", expr(e), string(k), emit(body)),
            Op::Component(k, attrs, children) => {
                let args = bindings(attrs);
                format!(
                    "Op::Component({},vec![{args}],{})",
                    string(k),
                    emit(children)
                )
            }
        };
        result.push_str("ops.push(");
        result.push_str(&code);
        result.push_str(");\n")
    }
    result.push_str("ops\n} block()}");
    result
}
