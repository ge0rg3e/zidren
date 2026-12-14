use zidren_actions::{Data, HttpContext, Job, Result, invalid, json};

pub fn handle(ctx: &HttpContext, job: &Job) -> Result<Data> {
    if job.name != "sample" {
        return Err(invalid("Unknown job."));
    }
    let sample = json!({"source": job.payload["source"], "id": &job.id[..8]});
    ctx.cache().put("demo:last", sample.clone(), 20)?;
    Ok(sample)
}
