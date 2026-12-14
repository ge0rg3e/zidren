use zidren_actions::{Data, Error, Form, HttpContext, Result, json};

pub fn load(ctx: &HttpContext) -> Result<Data> {
    Ok(json!({"driver": ctx.cache().driver()}))
}

pub fn action(ctx: &mut HttpContext, name: &str, _: &Form) -> Result<()> {
    match name {
        "sample" => {
            ctx.jobs().dispatch("sample", json!({"source": "Manual"}))?;
            ctx.success("Sample queued.");
        }
        "clear" => {
            ctx.cache().forget("demo:last")?;
            ctx.success("Cache cleared.");
        }
        _ => return Err(Error::Forbidden),
    }
    Ok(())
}
