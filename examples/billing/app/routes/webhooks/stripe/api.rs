use zidren_actions::{Context, Data, Result, StripeEvent, json};

pub fn webhook(ctx: &Context, event: StripeEvent) -> Result<Data> {
    let update = if let Some(dispute) = event.dispute()? {
        Some(("Dispute", dispute.status))
    } else {
        event.refund()?.map(|refund| {
            (
                "Refund",
                refund.status.unwrap_or_else(|| "unknown".to_owned()),
            )
        })
    };
    if let Some((kind, status)) = update
        && let Some(user) = event.user_id(ctx)?
    {
        ctx.db.execute(
            "INSERT INTO billing_events(event_id,user_id,kind,status) VALUES(?1,?2,?3,?4)
             ON CONFLICT(event_id) DO NOTHING",
            (&event.id, user, kind, status),
        )?;
    }
    let session = &event.data.object;
    if matches!(
        event.event_type.as_str(),
        "checkout.session.completed" | "checkout.session.async_payment_succeeded"
    ) && session["payment_status"] == "paid"
        && let Some(user) = event.user_id(ctx)?
        && let Some(id) = session["id"].as_str()
    {
        ctx.db.execute(
            "INSERT INTO billing_receipts(session_id,user_id) VALUES(?1,?2)
             ON CONFLICT(session_id) DO NOTHING",
            (id, user),
        )?;
    }
    Ok(json!({"received": true}))
}
