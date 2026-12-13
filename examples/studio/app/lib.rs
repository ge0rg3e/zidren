use serde::Deserialize;
use zidren_actions::{
    Context, Data, Result, invalid, json,
    rusqlite::{Row, params},
};

#[derive(Deserialize)]
pub struct Task {
    title: String,
    category: String,
}

pub fn task_title(input: &str) -> Result<&str> {
    let title = input.trim();
    if !(1..=120).contains(&title.chars().count()) {
        return Err(invalid("Enter a task of 1 to 120 characters."));
    }
    Ok(title)
}

impl Task {
    pub fn fields(&self) -> Result<(&str, &str)> {
        let title = task_title(&self.title)?;
        if !matches!(
            self.category.as_str(),
            "Design" | "Product" | "Engineering" | "Marketing"
        ) {
            return Err(invalid("Pick a valid category."));
        }
        Ok((title, &self.category))
    }
}

pub fn task_row(row: &Row<'_>) -> zidren_actions::rusqlite::Result<Data> {
    Ok(json!({
        "id": row.get::<_, i64>(0)?,
        "title": row.get::<_, String>(1)?,
        "category": row.get::<_, String>(2)?,
        "done": row.get::<_, bool>(3)?
    }))
}

pub fn tasks(ctx: &Context) -> Result<Vec<Data>> {
    let owner = ctx.require_user()?.id;
    let mut query = ctx.db.prepare(
        "SELECT id, title, category, done FROM tasks WHERE owner=?1 ORDER BY done, id DESC",
    )?;
    Ok(query
        .query_map([owner], task_row)?
        .collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn add(ctx: &Context, task: Task) -> Result<Data> {
    let owner = ctx.require_user()?.id;
    let (title, category) = task.fields()?;
    Ok(ctx.db.query_row(
        "INSERT INTO tasks(owner,title,category) VALUES(?1,?2,?3) RETURNING id,title,category,done",
        params![owner, title, category],
        task_row,
    )?)
}
