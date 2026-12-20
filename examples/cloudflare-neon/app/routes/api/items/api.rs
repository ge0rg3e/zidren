use zidren_actions::{Data, HttpContext, Result, invalid};

pub async fn get(ctx: &HttpContext) -> Result<Vec<Data>> {
    ctx.sql(
        "SELECT id, title FROM zidren_items ORDER BY id DESC LIMIT 50",
        &[],
    )
    .await
}

pub async fn post(ctx: &HttpContext, body: Data) -> Result<Vec<Data>> {
    let title = body["title"].as_str().unwrap_or_default().trim();
    if !(1..=120).contains(&title.chars().count()) {
        return Err(invalid("Enter a title of 1 to 120 characters."));
    }
    ctx.sql(
        "INSERT INTO zidren_items (title) VALUES ($1) RETURNING id",
        &[title],
    )
    .await?;
    get(ctx).await
}
