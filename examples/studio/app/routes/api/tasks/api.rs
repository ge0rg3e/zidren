use crate::app;
use zidren_actions::{Context, Data, Result, invalid, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let mut tasks = app::tasks(ctx)?;
    match ctx.query.get("status") {
        None | Some("all") => {}
        Some("open") => tasks.retain(|task| task["done"] == false),
        Some("done") => tasks.retain(|task| task["done"] == true),
        _ => return Err(invalid("Use status=open, done or all.")),
    }
    Ok(json!({"tasks": tasks}))
}

pub fn post(ctx: &Context, task: app::Task) -> Result<Data> {
    app::add(ctx, task)
}
