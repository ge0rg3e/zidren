use zidren_actions::{Context, Data, Job, Result, invalid, json};

pub fn handle(_ctx: &Context, job: &Job) -> Result<Data> {
    if job.name != "analyze" {
        return Err(invalid("Unknown job."));
    }
    let text = job.payload["text"]
        .as_str()
        .ok_or_else(|| invalid("Missing text."))?;
    // Make the running state observable and simulate a transient failure on demand.
    std::thread::sleep(std::time::Duration::from_millis(1500));
    if job.payload["retry"] == true && job.attempt == 1 {
        return Err(invalid("Simulated interruption."));
    }
    Ok(json!(format!(
        "{} words / {} characters",
        text.split_whitespace().count(),
        text.chars().count()
    )))
}
