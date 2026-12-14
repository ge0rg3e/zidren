use zidren_actions::{Data, HttpContext, Result, json};

fn clock(unix: i64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        unix / 3600 % 24,
        unix / 60 % 60,
        unix % 60
    )
}

pub fn get(ctx: &HttpContext) -> Result<Data> {
    // Only the three fixed, public demo schedules are visible here.
    let mut rows = Vec::new();
    for (key, name, interval) in [
        ("heartbeat", "Worker heartbeat", "Every 10 seconds"),
        ("daily", "Daily report", "Daily at 09:00 UTC"),
        ("weekly", "Weekly report", "Mondays at 09:00 UTC"),
    ] {
        let state = ctx.jobs().schedule_status(key)?;
        let remaining = state.as_ref().map_or(0, |s| (s.next_at - s.now).max(0));
        let next = match state.as_ref() {
            None => "Waiting for worker".to_owned(),
            Some(_) if remaining == 0 => "Due now".to_owned(),
            Some(_) if remaining < 60 => format!("In {remaining}s"),
            Some(_) if remaining < 3600 => format!("In {}m", remaining / 60),
            Some(_) if remaining < 86400 => {
                format!("In {}h {}m", remaining / 3600, remaining / 60 % 60)
            }
            Some(_) => format!("In {}d {}h", remaining / 86400, remaining / 3600 % 24),
        };
        rows.push(json!({
            "key": key, "name": name, "interval": interval, "next": next,
            "count": state.as_ref().map_or(0, |s| s.dispatches),
            "last": state.as_ref().and_then(|s| s.last_at).map_or_else(|| "No runs yet".to_owned(), |t| format!("{} UTC",clock(t))),
            "status": state.as_ref().and_then(|s|s.last_status.as_deref()).unwrap_or("waiting"),
            "progress": (10-remaining).clamp(0,10)
        }));
    }
    Ok(json!(rows))
}
