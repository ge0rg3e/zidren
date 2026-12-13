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
    let books = match ctx.query.get("available") {
        None => books,
        Some("true") => books.filter("available", true),
        Some("false") => books.filter("available", false),
        _ => return Err(invalid("Use available=true or available=false.")),
    };
    let books = match ctx.query.get("sort") {
        None | Some("id") => books.order_by("id"),
        Some("-id") => books.order_by_desc("id"),
        Some("title") => books.order_by("title").order_by("id"),
        Some("-title") => books.order_by_desc("title").order_by("id"),
        _ => return Err(invalid("Sort by id, -id, title or -title.")),
    };
    let driver = ctx.orm.driver();
    let page = ctx.query.get("page");
    let size = ctx.query.get("per_page");
    if page.is_none() && size.is_none() {
        return Ok(json!({"driver": driver, "books": books.all()?}));
    }
    let page = page
        .unwrap_or("1")
        .parse::<u32>()
        .map_err(|_| invalid("Use a positive page number."))?;
    let size = size
        .unwrap_or("20")
        .parse::<u32>()
        .ok()
        .filter(|n| (1..=100).contains(n))
        .ok_or_else(|| invalid("Use a page size from 1 to 100."))?;
    let result = books.paginate(page, size)?;
    Ok(json!({
        "driver": driver,
        "books": result.items,
        "pagination": {
            "page": result.page, "per_page": result.per_page,
            "total": result.total, "last_page": result.last_page
        }
    }))
}
