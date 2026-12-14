use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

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
    let basic = std::env::var("ZIDREN_STRIPE_PLANS")
        .unwrap_or_default()
        .split(',')
        .any(|p| p.trim().starts_with("basic:subscription:"));
    let projects: i64 = ctx.db.query_row(
        "SELECT COUNT(*) FROM billing_projects WHERE user_id=?1",
        [user.id],
        |r| r.get(0),
    )?;
    let mut statement = ctx.db.prepare(
        "SELECT rowid,kind,status FROM billing_events WHERE user_id=?1 ORDER BY rowid DESC LIMIT 5",
    )?;
    let updates = statement
        .query_map([user.id], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "kind": r.get::<_, String>(1)?,
                "status": r.get::<_, String>(2)?.replace('_', " "),
            }))
        })?
        .collect::<zidren_actions::rusqlite::Result<Vec<_>>>()?;
    let pack = ctx.payments().pack_credits("pack")?.unwrap_or(0);
    Ok(json!({
        "configured": configured, "receipts": receipts, "projects": projects,
        "basic": basic, "pack": pack, "updates": updates, "has_updates": !updates.is_empty(),
    }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name == "use_credit" {
        let operation = form.get("operation")?.ok_or(Error::Forbidden)?;
        if operation.len() != 64 || !operation.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(invalid("Invalid operation."));
        }
        ctx.payments()
            .spend_credits(1, &format!("demo:{operation}"))?;
        return Ok(());
    }
    if name != "create_project" {
        return Err(Error::Forbidden);
    }
    let payments = ctx.payments();
    payments.require_plan("pro")?;
    let owner = ctx.require_user()?.id;
    let limit = payments.limit("projects")?.ok_or(Error::Forbidden)?;
    // SQLite serializes the count and insertion in this single write.
    let inserted = ctx.db.execute(
        "INSERT INTO billing_projects(user_id) SELECT ?1
         WHERE (SELECT COUNT(*) FROM billing_projects WHERE user_id=?1) < ?2",
        (owner, limit),
    )?;
    if inserted == 0 {
        return Err(invalid("Project limit reached."));
    }
    Ok(())
}
