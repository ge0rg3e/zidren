use serde::Deserialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Deserialize)]
pub struct Draft {
    title: String,
}

fn preview(method: &str, draft: Draft) -> Result<Data> {
    let title = draft.title.trim();
    if title.is_empty() || title.chars().count() > 80 {
        return Err(invalid("Enter a title with 1 to 80 characters."));
    }
    Ok(json!({ "method": method, "title": title }))
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "GET", "title": "Launch day" }))
}

pub fn post(_: &Context, draft: Draft) -> Result<Data> {
    preview("POST", draft)
}

pub fn put(_: &Context, draft: Draft) -> Result<Data> {
    preview("PUT", draft)
}

pub fn patch(_: &Context, draft: Draft) -> Result<Data> {
    preview("PATCH", draft)
}

pub fn delete(_: &Context) -> Result<Data> {
    Ok(json!({ "method": "DELETE", "title": "Draft removed" }))
}
