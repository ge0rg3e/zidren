use zidren_actions::{Data, HttpContext, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    let cache = ctx.cache();
    let sample = cache.get("demo:last")?.unwrap_or_default();
    let schedule = ctx.jobs().schedule_status("sample")?;
    Ok(json!({
        "driver": cache.driver(),
        "id": sample["id"].as_str().unwrap_or_default(),
        "source": sample["source"].as_str().unwrap_or("Empty"),
        "next": schedule.map_or_else(|| "Waiting for worker".to_owned(), |s|
            format!("{}s", (s.next_at - s.now).max(0))),
    }))
}
