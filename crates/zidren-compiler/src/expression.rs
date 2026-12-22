use anyhow::{Result, bail};
use std::collections::BTreeSet;
use syn::{BinOp, Expr as E, Lit, UnOp};
use zidren_runtime::{Expr, Value};

pub fn ident(s: &str) -> bool {
    !s.is_empty() && s != "_" && !s.starts_with("r#") && syn::parse_str::<syn::Ident>(s).is_ok()
}
pub fn parse(
    input: &str,
    known: &BTreeSet<String>,
    auth: &super::AuthReads,
    form_action: bool,
) -> Result<Expr> {
    let expr = syn::parse_str(input)?;
    if form_action
        && let E::Field(field) = &expr
        && let E::Path(base) = &*field.base
        && let Some(provider) = base.path.get_ident()
        && !known.contains(&provider.to_string())
        && let syn::Member::Named(key) = &field.member
    {
        let name = key.to_string();
        match provider.to_string().as_str() {
            "auth" if !super::AUTH_ACTIONS.contains(&name.as_str()) => {
                bail!("Unknown authentication action 'auth.{name}'")
            }
            "stripe" if !super::STRIPE_ACTIONS.contains(&name.as_str()) => {
                bail!("Unknown Stripe action 'stripe.{name}'")
            }
            "auth" | "stripe" => {
                return Ok(Expr::Field(
                    Box::new(Expr::Var("actions".into())),
                    format!("{provider}.{name}"),
                ));
            }
            _ => {}
        }
    }
    lower(expr, known, auth)
}
pub(super) fn lower(e: E, known: &BTreeSet<String>, auth: &super::AuthReads) -> Result<Expr> {
    let sub = |e: Box<E>| lower(*e, known, auth).map(Box::new);
    Ok(match e {
        E::Call(call) if matches!(&*call.func,E::Path(p) if p.path.is_ident("t")) => {
            let Some(E::Lit(syn::ExprLit {
                lit: Lit::Str(key), ..
            })) = call.args.first()
            else {
                bail!("Expected t(\"key\")")
            };
            if call.args.len() != 1 || key.value().is_empty() {
                bail!("Expected one nonempty translation key")
            }
            Expr::Translate(key.value())
        }
        E::Lit(l) => Expr::Lit(match l.lit {
            Lit::Str(s) => Value::Text(s.value()),
            Lit::Bool(b) => Value::Bool(b.value),
            Lit::Int(n) => Value::Num(n.base10_parse()?),
            _ => bail!("Expected a string, integer or boolean"),
        }),
        E::Paren(p) => lower(*p.expr, known, auth)?,
        E::MethodCall(call)
            if matches!(&*call.receiver, E::Path(p) if p.path.is_ident("payments"))
                && !known.contains("payments") =>
        {
            if call.method != "has_plan" || call.turbofish.is_some() || call.args.len() != 1 {
                bail!("Expected payments.has_plan(name)")
            }
            auth.any.set(true);
            auth.plans.set(true);
            let name = call.args.into_iter().next().unwrap();
            Expr::TextMethod(
                "contains",
                Box::new(Expr::Field(
                    Box::new(Expr::Var("$auth".into())),
                    "plans".into(),
                )),
                Some(sub(Box::new(name))?),
            )
        }
        E::MethodCall(call) => {
            let Some(&(name, arity, signature)) = super::TEXT_METHODS
                .iter()
                .find(|(name, _, _)| call.method == *name)
            else {
                bail!("Unknown text method '{}'", call.method)
            };
            if call.turbofish.is_some() || call.args.len() != arity {
                bail!("Expected {signature}")
            }
            let receiver = sub(call.receiver)?;
            let argument = call
                .args
                .into_iter()
                .next()
                .map(|arg| lower(arg, known, auth).map(Box::new))
                .transpose()?;
            Expr::TextMethod(name, receiver, argument)
        }
        E::Array(a) => Expr::Array(
            a.elems
                .into_iter()
                .map(|e| lower(e, known, auth))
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
            if matches!(&*f.base, E::Path(base) if base.path.is_ident("payments"))
                && !known.contains("payments")
            {
                match key.to_string().as_str() {
                    "plans" => auth.plans.set(true),
                    "credits" => auth.credits.set(true),
                    _ => bail!(
                        "Expected payments.credits, payments.plans or payments.has_plan(name)"
                    ),
                }
                auth.any.set(true);
                return Ok(Expr::Field(
                    Box::new(Expr::Var("$auth".into())),
                    key.to_string(),
                ));
            }
            if matches!(&*f.base, E::Path(base) if base.path.is_ident("stripe"))
                && !known.contains("stripe")
            {
                match key.to_string().as_str() {
                    "subscriptions" => auth.subscriptions.set(true),
                    "invoices" => auth.invoices.set(true),
                    _ => bail!(
                        "Expected stripe.subscriptions or stripe.invoices. Use Stripe actions on <form action={{...}}>"
                    ),
                }
                auth.any.set(true);
                return Ok(Expr::Field(
                    Box::new(Expr::Var("$auth".into())),
                    key.to_string(),
                ));
            }
            if matches!(&*f.base, E::Path(base) if base.path.is_ident("auth"))
                && !known.contains("auth")
            {
                if !super::AUTH_FIELDS.contains(&key.to_string().as_str()) {
                    bail!(
                        "Expected auth.{{{}}}. Use authentication actions on <form action={{...}}>",
                        super::AUTH_FIELDS.join(", ")
                    )
                }
                auth.any.set(true);
                if key == "organization" {
                    auth.organizations.set(Some(true));
                } else if key == "organizations"
                    || key == "has_organization"
                    || key == "organization_audit_log"
                {
                    if key == "organization_audit_log" {
                        auth.organization_audit.set(true);
                    }
                    if auth.organizations.get().is_none() {
                        auth.organizations.set(Some(false));
                    }
                }
                if key == "sessions" {
                    auth.sessions.set(true);
                } else if key == "pending_invitations" {
                    auth.pending_invitations.set(true);
                } else if key == "passkeys" {
                    auth.passkeys.set(true);
                }
                return Ok(Expr::Field(
                    Box::new(Expr::Var("$auth".into())),
                    key.to_string(),
                ));
            }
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
        E::If(branch) => {
            let single = |block: syn::Block| {
                let mut body = block.stmts.into_iter();
                match (body.next(), body.next()) {
                    (Some(syn::Stmt::Expr(expr, None)), None) => Ok(Box::new(expr)),
                    _ => bail!("Expected one expression per if branch"),
                }
            };
            let Some((_, other)) = branch.else_branch else {
                bail!("Expected else branch")
            };
            let E::Block(other) = *other else {
                bail!("Expected else block")
            };
            Expr::If(
                sub(branch.cond)?,
                sub(single(branch.then_branch)?)?,
                sub(single(other.block)?)?,
            )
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
        _ => bail!(
            "Unsupported expression in Zidren {}",
            env!("CARGO_PKG_VERSION")
        ),
    })
}
