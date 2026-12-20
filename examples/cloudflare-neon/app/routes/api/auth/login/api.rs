use zidren_actions::{Data, HttpContext, Result, invalid, json};
pub fn post(_: &HttpContext, body: Data) -> Result<Data> {
    if body.get("email").and_then(Data::as_str).is_none() {
        return Err(invalid("Email is required."));
    }
    Ok(json!({"authenticated": true}))
}
