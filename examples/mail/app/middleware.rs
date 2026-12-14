use zidren_actions::{HttpContext, Request, Result};

pub fn handle(_: &HttpContext, request: &Request<'_>) -> Result<()> {
    if request.method == "POST" {
        request.limit("mail", 10, 60)?;
    }
    Ok(())
}
