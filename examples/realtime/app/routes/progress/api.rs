use zidren_actions::{HttpContext, Result, Stream, stream_html};

pub fn stream(_ctx: &HttpContext) -> Result<Stream> {
    Ok(stream_html(
        "<!doctype html><title>Report</title><main><h1>Report</h1>",
        |out| async move {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            let _ = out.send("<p>Finished</p></main>".into()).await;
        },
    ))
}
