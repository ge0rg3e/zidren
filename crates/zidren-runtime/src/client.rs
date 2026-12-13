use super::*;
use std::fmt::Write;

#[derive(Default, Clone)]
pub(super) struct Scope {
    pub values: Env,
    pub refs: BTreeMap<String, String>,
}

#[derive(Default)]
pub(super) struct Client {
    program: String,
    next: usize,
}

// Generated expressions only contain compiler-selected operators, numeric
// references, and JSON literals. No template source is evaluated in the browser.
fn literal(v: &Value) -> Result<String> {
    match v {
        Value::Object(_) => Err("Pass a scalar field to the interactive component".into()),
        Value::Text(s) => Ok(serde_json::to_string(s).unwrap().replace('<', "\\u003c")),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Num(n) if n.unsigned_abs() <= 9_007_199_254_740_991 => Ok(n.to_string()),
        Value::Num(_) => Err("Reactive integer exceeds JavaScript's safe range".into()),
        Value::List(items) => Ok(format!(
            "[{}]",
            items
                .iter()
                .map(literal)
                .collect::<Result<Vec<_>>>()?
                .join(",")
        )),
    }
}

impl Expr {
    pub(super) fn reactive(&self, scope: &Scope) -> bool {
        match self {
            Self::Var(k) => scope.refs.contains_key(k),
            Self::Bin(_, a, b) => a.reactive(scope) || b.reactive(scope),
            Self::Not(a) => a.reactive(scope),
            Self::Array(list) => list.iter().any(|e| e.reactive(scope)),
            _ => false,
        }
    }

    fn javascript(&self, scope: &Scope, params: &Params) -> Result<String> {
        let js = |e: &Expr| e.javascript(scope, params);
        match self {
            Self::Var(k) if scope.refs.contains_key(k) => Ok(scope.refs[k].clone()),
            Self::Bin(op, a, b) => {
                let op = match op.as_str() {
                    "==" => "===",
                    "!=" => "!==",
                    other => other,
                };
                let code = format!("({}{op}{})", js(a)?, js(b)?);
                if op == "/" {
                    Ok(format!("Math.trunc({code})"))
                } else {
                    Ok(code)
                }
            }
            Self::Not(a) => Ok(format!("(!{})", js(a)?)),
            Self::Array(items) => Ok(format!(
                "[{}]",
                items.iter().map(js).collect::<Result<Vec<_>>>()?.join(",")
            )),
            _ => literal(&self.eval(&scope.values, params)?),
        }
    }
}

impl Client {
    fn id(&mut self) -> usize {
        let id = self.next;
        self.next += 1;
        id
    }
    pub fn state(&mut self, value: &Value) -> Result<String> {
        let id = self.id();
        writeln!(self.program, "let s{id}={};", literal(value)?).unwrap();
        Ok(format!("s{id}"))
    }
    pub fn derive(&mut self, expr: &Expr, scope: &Scope, params: &Params) -> Result<String> {
        let id = self.id();
        writeln!(
            self.program,
            "const d{id}=()=>{};",
            expr.javascript(scope, params)?
        )
        .unwrap();
        Ok(format!("d{id}()"))
    }
    fn target(&mut self, html: &mut String) -> usize {
        let id = self.id();
        write!(html, " data-zidren-{id}").unwrap();
        writeln!(
            self.program,
            "const e{id}=document.querySelector('[data-zidren-{id}]');"
        )
        .unwrap();
        id
    }
    pub fn watch(
        &mut self,
        out: &mut String,
        attr: &str,
        expr: &Expr,
        scope: &Scope,
        params: &Params,
    ) -> Result<()> {
        let id = self.target(out);
        let expr = expr.javascript(scope, params)?;
        writeln!(self.program, "watch(()=>update(e{id},{attr:?},{expr}));").unwrap();
        Ok(())
    }
    pub fn event(
        &mut self,
        out: &mut String,
        event: &str,
        body: &Bindings,
        scope: &Scope,
        params: &Params,
    ) -> Result<()> {
        let id = self.target(out);
        writeln!(self.program, "e{id}.addEventListener({event:?},()=>{{").unwrap();
        for (k, v) in body {
            writeln!(
                self.program,
                "{}={};",
                scope.refs[k],
                v.javascript(scope, params)?
            )
            .unwrap();
        }
        self.program.push_str("refresh();});\n");
        Ok(())
    }
    pub fn bind(&mut self, out: &mut String, attr: &str, key: &str, scope: &Scope) -> Result<()> {
        let id = self.target(out);
        let state = &scope.refs[key];
        let value = match (&scope.values[key], attr) {
            (Value::Bool(_), "checked") => format!("e{id}.checked"),
            (Value::Num(_), "value") => format!("Math.trunc(Number(e{id}.value)||0)"),
            (Value::Text(_), "value") => format!("e{id}.value"),
            _ => return Err(format!("Invalid binding bind:{attr} on {key}")),
        };
        writeln!(self.program,"watch(()=>update(e{id},{attr:?},{state}));e{id}.addEventListener('input',()=>{{{state}={value};refresh();}});").unwrap();
        Ok(())
    }
    pub fn finish(self, html: &mut String) {
        if self.program.is_empty() {
            return;
        }
        html.push_str(r##"<script type="module">
const effects=[];
const watch=fn=>effects.push(fn);
function refresh(){for(const fn of effects)fn()}
function update(node,key,value){
  if(key==="#text"){node.textContent=String(value);return}
  if(key==="value" && "value" in node){
    if(node.value!==String(value))node.value=String(value);
    return;
  }
  if(key==="checked" && "checked" in node)node.checked=value;
  if(typeof value==="boolean" && /^(disabled|checked|selected|readonly|required|hidden|multiple|autofocus|open|controls|inert|novalidate|autoplay|loop|muted|reversed)$/i.test(key)){
    node.toggleAttribute(key,value);return;
  }
  if(/^(href|src|action|formaction|xlink:href|data|poster)$/i.test(key)){
    try{if(!["http:","https:","mailto:","tel:"].includes(new URL(value,document.baseURI).protocol))throw 0}
    catch{node.removeAttribute(key);return}
  }
  if(node.getAttribute(key)!==String(value))node.setAttribute(key,String(value));
}
"##);
        // Keep literal strings from closing the inline module, even when
        // a parameter contains HTML. Comparisons use unescaped JS operators.
        html.push_str(&self.program);
        html.push_str("refresh();\n</script>");
    }
}
