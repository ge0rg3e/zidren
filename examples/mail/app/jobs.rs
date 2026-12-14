use zidren_actions::{Data, Error, HttpContext, Job, Result};

pub fn handle(ctx: &HttpContext, job: &Job) -> Result<Data> {
    if !ctx.mail_preview() || job.name != "welcome" {
        return Err(Error::Forbidden);
    }
    ctx.mail()
        .to("demo@example.org")
        .send_template("welcome", &job.payload)?;
    Ok(Data::Null)
}
