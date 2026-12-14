use zidren_actions::{Context, Request, Result};

pub fn handle(ctx: &Context, req: &Request<'_>) -> Result<()> {
    if req.route == "/private" {
        ctx.require_user()?;
    }
    if req.route == "/api/estimate" && req.method == "POST" {
        req.limit("quotes", 10, 60)?;
    }
    Ok(())
}
