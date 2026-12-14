use zidren_actions::{Data, Error, Form, HttpContext, Result, invalid, json};

pub fn load(ctx: &HttpContext) -> Result<Data> {
    Ok(json!({"preview":ctx.mail_preview()}))
}

pub fn action(ctx: &mut HttpContext, action: &str, form: &Form) -> Result<()> {
    if !ctx.mail_preview() {
        return Err(Error::Forbidden);
    }
    let name = form.get("name")?.unwrap_or_default().trim();
    if name.is_empty() || name.len() > 80 || name.chars().any(char::is_control) {
        return Err(invalid("Enter a name of up to 80 bytes."));
    }
    match (action, form.get("delivery")?) {
        ("welcome", Some("direct")) => {
            ctx.mail()
                .to("demo@example.org")
                .send_template("welcome", json!({"name":name}))?;
            ctx.success("Saved to the local inbox.");
        }
        ("welcome", Some("job")) => {
            ctx.jobs().dispatch("welcome", json!({"name": name}))?;
            ctx.success("Welcome email queued. Check the local inbox in a moment.");
        }
        _ => return Err(Error::Forbidden),
    }
    Ok(())
}
