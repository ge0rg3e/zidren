use zidren_actions::{Data, HttpContext, Result, json};
pub fn get(_: &HttpContext) -> Result<Data> {
    Ok(json!({"ok": true, "service": "zidren-neon"}))
}
