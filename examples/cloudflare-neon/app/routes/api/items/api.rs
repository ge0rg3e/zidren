use zidren_actions::{Data, HttpContext, Result, invalid};

pub async fn get(ctx: &HttpContext) -> Result<Vec<Data>> {
    let user = ctx.require_user().await?;
    recent(ctx, user.id).await
}

async fn recent(ctx: &HttpContext, owner: i64) -> Result<Vec<Data>> {
    ctx.sql(
        "SELECT id, title FROM zidren_items WHERE user_id = $1 ORDER BY id DESC LIMIT 50",
        &[&owner.to_string()],
    )
    .await
}

pub async fn post(ctx: &HttpContext, body: Data) -> Result<Vec<Data>> {
    let user = ctx.require_user().await?;
    let title = body["title"].as_str().unwrap_or_default().trim();
    if !(1..=120).contains(&title.chars().count()) {
        return Err(invalid("Enter a title of 1 to 120 characters."));
    }
    ctx.sql(
        "INSERT INTO zidren_items (title, user_id) VALUES ($1, $2) RETURNING id",
        &[title, &user.id.to_string()],
    )
    .await?;
    recent(ctx, user.id).await
}
