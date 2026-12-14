use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    ctx.require_user()?;
    let jobs = ctx.jobs();
    match name {
        "analyze" => {
            let text = form.get("text")?.unwrap_or_default().trim();
            if text.is_empty() || text.len() > 2000 {
                return Err(invalid("Enter up to 2000 bytes of text."));
            }
            let delay = match form.get("delay")? {
                Some("now") => 0,
                Some("later") => 30,
                _ => return Err(Error::Forbidden),
            };
            let retry = form.get("retry")? == Some("yes");
            jobs.delay(delay)
                .attempts(3)
                .dispatch("analyze", json!({"text": text, "retry": retry}))?;
            ctx.success("Analysis queued. You can leave this page and return later.");
        }
        "cancel" => jobs.cancel(form.get("id")?.ok_or(Error::NotFound)?)?,
        "retry" => jobs.retry(form.get("id")?.ok_or(Error::NotFound)?)?,
        _ => return Err(Error::Forbidden),
    }
    Ok(())
}
