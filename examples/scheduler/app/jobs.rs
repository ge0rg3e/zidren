use zidren_actions::{Data, HttpContext, Job, Result, invalid, json};

pub fn handle(ctx: &HttpContext, job: &Job) -> Result<Data> {
    match job.name.as_str() {
        "heartbeat" => {
            // Keep the running state visible for one poll.
            std::thread::sleep(std::time::Duration::from_millis(1400));
            Ok(json!("ok"))
        }
        "report" => {
            let heartbeats = ctx.jobs().schedule_status("heartbeat")?;
            Ok(json!({
                "range": job.payload["range"],
                "total_heartbeats": heartbeats.map_or(0, |s| s.dispatches)
            }))
        }
        _ => Err(invalid("Unknown job.")),
    }
}
