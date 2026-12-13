use crate::app;
use serde::Deserialize;
use zidren_actions::{
    Context, Data, Error, Result,
    rusqlite::{OptionalExtension, Params, params},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    done: bool,
}

#[derive(Deserialize)]
pub struct Replacement {
    #[serde(flatten)]
    task: app::Task,
    done: bool,
}

fn task(ctx: &Context, sql: &str, values: impl Params) -> Result<Data> {
    ctx.db
        .query_row(sql, values, app::task_row)
        .optional()?
        .ok_or(Error::NotFound)
}

fn key(ctx: &Context) -> Result<(i64, i64)> {
    let owner = ctx.require_user()?.id;
    let id = ctx.params["id"].parse().map_err(|_| Error::NotFound)?;
    Ok((owner, id))
}

pub fn get(ctx: &Context) -> Result<Data> {
    task(
        ctx,
        "SELECT id,title,category,done FROM tasks WHERE owner=?1 AND id=?2",
        key(ctx)?,
    )
}

pub fn put(ctx: &Context, input: Replacement) -> Result<Data> {
    let (owner, id) = key(ctx)?;
    let (title, category) = input.task.fields()?;
    task(
        ctx,
        "UPDATE tasks SET title=?3, category=?4, done=?5 WHERE owner=?1 AND id=?2 RETURNING id,title,category,done",
        params![owner, id, title, category, input.done],
    )
}

pub fn patch(ctx: &Context, input: Progress) -> Result<Data> {
    let (owner, id) = key(ctx)?;
    task(
        ctx,
        "UPDATE tasks SET done=?3 WHERE owner=?1 AND id=?2 RETURNING id,title,category,done",
        params![owner, id, input.done],
    )
}

pub fn delete(ctx: &Context) -> Result<Data> {
    task(
        ctx,
        "DELETE FROM tasks WHERE owner=?1 AND id=?2 RETURNING id,title,category,done",
        key(ctx)?,
    )
}
