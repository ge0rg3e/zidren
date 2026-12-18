use serde::Deserialize;
use zidren_actions::{Data, HttpContext, Result, invalid, json};

#[derive(Deserialize)]
pub struct Badge {
    name: String,
}

fn preview(badge: Badge) -> Result<Data> {
    let name = badge.name.trim();
    if name.is_empty() || name.chars().count() > 40 {
        return Err(invalid("Enter a name of up to 40 characters."));
    }
    Ok(json!({"name": name}))
}

pub fn get(_: &HttpContext) -> Result<Data> {
    Ok(json!({"name":"Guest"}))
}

pub fn post(_: &HttpContext, badge: Badge) -> Result<Data> {
    preview(badge)
}

pub fn put(_: &HttpContext, badge: Badge) -> Result<Data> {
    preview(badge)
}

pub fn patch(_: &HttpContext, badge: Badge) -> Result<Data> {
    preview(badge)
}

pub fn delete(_: &HttpContext) -> Result<Data> {
    Ok(json!({"name":""}))
}
