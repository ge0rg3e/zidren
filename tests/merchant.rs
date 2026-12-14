// Copied only into the isolated protocol fixture. No merchant writes in the demo.
use zidren_actions::{Context, Data, Error, Result, json};

pub fn post(ctx: &Context, input: Data) -> Result<Data> {
    if std::env::var("STRIPE_SECRET_KEY").as_deref() != Ok("sk_test_zidren_local") {
        return Err(Error::Forbidden);
    }
    let merchant = if let Some(org) = input["org"].as_str() {
        ctx.stripe().merchant_organization(org)?
    } else {
        ctx.stripe().merchant_user(1)?
    };
    let id = input["id"].as_str().ok_or(Error::Forbidden)?;
    let op = input["op"].as_str().unwrap_or_default();
    Ok(match input["action"].as_str() {
        Some("refund") => json!(merchant.refund(id, input["amount"].as_i64(), op)?),
        Some("read") => json!(merchant.get_refund(id)?),
        Some("dispute") => json!(merchant.dispute(id)?),
        Some("stage") => json!(merchant.stage_evidence(id, "Proof of delivery", op)?),
        Some("send") => json!(merchant.submit_evidence(id, op)?),
        Some("accept") => json!(merchant.accept_dispute(id, op)?),
        _ => return Err(Error::Forbidden),
    })
}
