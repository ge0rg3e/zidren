use zidren_actions::{Data, Error, HttpContext, Result};

pub async fn get(ctx: &HttpContext) -> Result<Data> {
    let id = ctx.params.get("id").ok_or(Error::NotFound)?;
    id.parse::<i32>().map_err(|_| Error::NotFound)?;
    ctx.sql("SELECT id, title FROM zidren_items WHERE id = $1", &[id])
        .await?
        .pop()
        .ok_or(Error::NotFound)
}
