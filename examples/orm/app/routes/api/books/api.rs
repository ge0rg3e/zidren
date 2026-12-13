use serde::Serialize;
use zidren_actions::{Context, Data, Model, Result, invalid, json};

#[derive(sqlx::FromRow, Serialize)]
struct Book {
    id: i64,
    title: String,
    available: bool,
}

impl Model for Book {
    const TABLE: &'static str = "books";
}

pub fn get(ctx: &Context) -> Result<Data> {
    let books = ctx.orm.model::<Book>();
    let rows = match ctx.query.get("available") {
        None => books.all()?,
        Some("true") => books.filter("available", true).all()?,
        Some("false") => books.filter("available", false).all()?,
        _ => return Err(invalid("Use available=true or available=false.")),
    };
    Ok(json!({"driver": ctx.orm.driver(), "books": rows}))
}
