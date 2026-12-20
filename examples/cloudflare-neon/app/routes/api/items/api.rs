use zidren_actions::{Context, Data, Result, invalid};

pub async fn get(ctx: &Context) -> Result<Vec<Data>> {
    ctx.neon(
        "SELECT id, title FROM zidren_items ORDER BY id DESC LIMIT 50",
        &[],
    )
    .await
}

pub async fn post(ctx: &Context, body: Data) -> Result<Vec<Data>> {
    let title = body["title"].as_str().unwrap_or_default().trim();
    if !(1..=120).contains(&title.chars().count()) {
        return Err(invalid("Enter a title of 1 to 120 characters."));
    }
    ctx.neon(
        "INSERT INTO zidren_items (title) VALUES ($1) RETURNING id",
        &[title],
    )
    .await?;
    get(ctx).await
}
