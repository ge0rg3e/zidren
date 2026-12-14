use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let payments = ctx.payments();
    payments.require_plan("pro")?;
    let used: u64 = ctx.db.query_row(
        "SELECT COUNT(*) FROM billing_projects WHERE user_id=?1",
        [ctx.require_user()?.id],
        |row| row.get(0),
    )?;
    payments.check_limit("projects", used)?;
    Ok(json!({"used": used, "limit": payments.limit("projects")?}))
}
