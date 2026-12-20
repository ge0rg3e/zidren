use zidren_actions::{Data, Error, HttpContext, Result};

pub async fn get(ctx: &HttpContext) -> Result<Data> {
    let user = ctx.require_user().await?;
    let id = ctx.params.get("id").ok_or(Error::NotFound)?;
    id.parse::<i32>().map_err(|_| Error::NotFound)?;
    ctx.sql(
        "SELECT id, title FROM zidren_items WHERE id = $1 AND user_id = $2",
        &[id, &user.id.to_string()],
    )
    .await?
    .pop()
    .ok_or(Error::NotFound)
}
