use zidren_actions::{Context, Data, Result, json};
pub fn get(_: &Context) -> Result<Data> { Ok(json!({"ok": true, "service": "zidren-cloudflare"})) }
