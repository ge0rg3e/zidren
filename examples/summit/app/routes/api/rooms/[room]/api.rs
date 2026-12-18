use zidren_actions::{Data, Error, HttpContext, Result, json};

pub fn get(ctx: &HttpContext) -> Result<Data> {
    match ctx.params["room"].as_str() {
        "hall" => Ok(json!({"name":"Hall","floor":"Ground floor","capacity":240})),
        "studio" => Ok(json!({"name":"Studio","floor":"First floor","capacity":48})),
        _ => Err(Error::NotFound),
    }
}
