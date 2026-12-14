use zidren_actions::{Context, Data, Error, Form, ImageFormat, Result, invalid, json};

pub fn load(ctx: &Context) -> Result<Data> {
    if ctx.user.is_none() {
        return Ok(json!({}));
    }
    let files = ctx.storage().list("library")?;
    let used = files.iter().map(|f| f.size).sum::<i64>();
    Ok(json!({
        "files": files, "count": files.len(),
        "used": format!("{:.2}", used as f64 / 1048576.0),
    }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    let storage = ctx.storage();
    let id = || form.get("id")?.ok_or(Error::NotFound);
    match name {
        "upload" => {
            let file = form.file("file")?;
            match form.get("format")? {
                Some("original") => storage.upload("library", file)?,
                Some("webp") => storage.upload_image("library", file, 1200, ImageFormat::WebP)?,
                Some("avif") => storage.upload_image("library", file, 1200, ImageFormat::Avif)?,
                _ => return Err(invalid("Choose an output format.")),
            };
        }
        "share" => ctx.success(storage.temporary_url(id()?, 900)?),
        "revoke" => storage.revoke(id()?)?,
        "delete" => storage.delete(id()?)?,
        _ => return Err(Error::Forbidden),
    }
    Ok(())
}
