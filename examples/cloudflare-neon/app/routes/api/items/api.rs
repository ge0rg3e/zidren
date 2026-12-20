use zidren_actions::{Context, Data, Result, json};
pub fn get(_: &Context) -> Result<Data> { Ok(json!([])) }
pub fn post(_: &Context, body: Data) -> Result<Data> { Ok(json!({"created": true, "item": body})) }
