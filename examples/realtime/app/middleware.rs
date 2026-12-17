use zidren_actions::{HttpContext, Request, Result};

pub fn handle(_ctx: &HttpContext, request: &Request) -> Result<()> {
    if matches!(request.route, "/socket" | "/feed") {
        request.limit("connections", 30, 60)?;
    }
    Ok(())
}
