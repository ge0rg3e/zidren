use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let rows = ctx
        .jobs()
        .recent()?
        .into_iter()
        .map(|job| {
            json!({
                "id": job.id,
                "label": format!("Analysis / {}", &job.id[..8]),
                "status": job.status,
                "attempts": job.attempts,
                "output": job.output.as_str().unwrap_or_default(),
            })
        })
        .collect::<Vec<_>>();
    Ok(json!(rows))
}
