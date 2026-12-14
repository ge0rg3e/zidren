use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let Some(user) = &ctx.user else {
        return Ok(json!({}));
    };
    let receipts: i64 = ctx.db.query_row(
        "SELECT COUNT(*) FROM billing_receipts WHERE user_id=?1",
        [user.id],
        |row| row.get(0),
    )?;
    let configured = std::env::var("STRIPE_SECRET_KEY").is_ok();
    Ok(json!({"configured": configured, "receipts": receipts}))
}
