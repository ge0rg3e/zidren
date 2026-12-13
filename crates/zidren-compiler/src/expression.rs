use anyhow::{Result, bail};
use std::collections::BTreeSet;
use syn::{BinOp, Expr as E, Lit, UnOp};
use zidren_runtime::{Expr, Value};

pub fn ident(s: &str) -> bool {
    !s.is_empty() && s != "_" && !s.starts_with("r#") && syn::parse_str::<syn::Ident>(s).is_ok()
}
pub fn parse(input: &str, known: &BTreeSet<String>) -> Result<Expr> {
    lower(syn::parse_str(input)?, known)
}
fn lower(e: E, known: &BTreeSet<String>) -> Result<Expr> {
    let sub = |e: Box<E>| lower(*e, known).map(Box::new);
    Ok(match e {
        E::Lit(l) => Expr::Lit(match l.lit {
            Lit::Str(s) => Value::Text(s.value()),
            Lit::Bool(b) => Value::Bool(b.value),
            Lit::Int(n) => Value::Num(n.base10_parse()?),
            _ => bail!("Expected a string, integer or boolean"),
        }),
        E::Paren(p) => lower(*p.expr, known)?,
        E::Array(a) => Expr::Array(
            a.elems
                .into_iter()
                .map(|e| lower(e, known))
                .collect::<Result<_>>()?,
        ),
        E::Field(f) if matches!(&*f.base,E::Path(p) if p.path.is_ident("params")) => {
            let syn::Member::Named(k) = f.member else {
                bail!("Expected params.name")
            };
            Expr::Param(k.to_string())
        }
        E::Field(f) => {
            let syn::Member::Named(key) = f.member else {
                bail!("Expected a field name")
            };
            if let E::Path(base) = &*f.base
                && let Some(id) = base.path.get_ident()
                && (id == "query" || id == "query_all")
                && !known.contains(&id.to_string())
            {
                return Ok(Expr::Query(key.to_string(), id == "query_all"));
            }
            Expr::Field(sub(f.base)?, key.to_string())
        }
        E::Path(p) => {
            let Some(name) = p.path.get_ident() else {
                bail!("Expected a binding")
            };
            let name = name.to_string();
            if !known.contains(&name) && !matches!(name.as_str(), "data" | "form" | "actions") {
                bail!("Unknown binding '{name}'")
            }
            Expr::Var(name)
        }
        E::Binary(b) => {
            let op = match b.op {
                BinOp::Add(_) => "+",
                BinOp::Sub(_) => "-",
                BinOp::Mul(_) => "*",
                BinOp::Div(_) => "/",
                BinOp::Rem(_) => "%",
                BinOp::Eq(_) => "==",
                BinOp::Ne(_) => "!=",
                BinOp::Gt(_) => ">",
                BinOp::Lt(_) => "<",
                BinOp::Ge(_) => ">=",
                BinOp::Le(_) => "<=",
                BinOp::And(_) => "&&",
                BinOp::Or(_) => "||",
                _ => bail!("Unsupported operator"),
            };
            Expr::Bin(op.into(), sub(b.left)?, sub(b.right)?)
        }
        E::Unary(u) => match u.op {
            UnOp::Not(_) => Expr::Not(sub(u.expr)?),
            UnOp::Neg(_) => Expr::Bin("-".into(), Box::new(Expr::Lit(Value::Num(0))), sub(u.expr)?),
            _ => bail!("Unsupported unary operator"),
        },
        _ => bail!("Unsupported expression in Zidren 0.1"),
    })
}
