use zidren_actions::{Context, Data, Error, Form, Result, Rule, json};

pub fn load(_: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "review" {
        return Err(Error::Forbidden);
    }
    form.validate(&[
        ("project", Rule::Required),
        ("project", Rule::Count(1, 1)),
        ("project", Rule::Max(40)),
        ("channel", Rule::Count(1, 2)),
        ("channel", Rule::OneOf(&["Web", "Mobile"])),
    ])?;
    ctx.success(format!("{} · {}", form.get("project")?.unwrap_or_default(), form.all("channel").join(" + ")));
    Ok(())
}
