use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json, rusqlite::params};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct Task {
    title: String,
    category: String,
}

#[derive(Deserialize)]
struct Selection {
    id: i64,
}

#[derive(Deserialize)]
struct Rename {
    id: i64,
    title: String,
}

fn task_title(input: &str) -> Result<&str> {
    let title = input.trim();
    if !(1..=120).contains(&title.chars().count()) {
        return Err(invalid("Enter a task of 1 to 120 characters."));
    }
    Ok(title)
}

pub fn load(ctx: &Context) -> Result<Data> {
    let Some(user) = &ctx.user else {
        return Ok(json!({"signed_in":false,"mail":ctx.mail_enabled()}));
    };
    let mut query = ctx.db.prepare(
        "SELECT id, title, category, done FROM tasks WHERE owner=?1 ORDER BY done, id DESC",
    )?;
    let tasks = query
        .query_map([user.id], |r| {
            Ok(json!({
                "id": r.get::<_, i64>(0)?,
                "title": r.get::<_, String>(1)?,
                "category": r.get::<_, String>(2)?,
                "done": r.get::<_, bool>(3)?
            }))
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let completed = tasks.iter().filter(|t| t["done"] == true).count();
    let total = tasks.len();
    Ok(json!({
        "signed_in": true,
        "mail": ctx.mail_enabled() && !ctx.is_guest()?,
        "verified": ctx.email_verified()?,
        "account": if ctx.is_guest()? { "Guest workspace" } else { &user.email },
        "tasks": tasks,
        "total": total,
        "remaining": total - completed,
        "completed": completed,
        "percent": (100 * completed).checked_div(total).unwrap_or(0),
    }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    match name {
        "login" | "register" if ctx.user.is_none() => {
            let input: Credentials = form.parse()?;
            if name == "login" {
                ctx.login(&input.email, &input.password)
            } else {
                ctx.register(&input.email, &input.password)
            }
        }
        "demo" if ctx.user.is_none() => {
            ctx.guest()?;
            let owner = ctx.require_user()?.id;
            let tx = ctx.db.transaction()?;
            for (title, category, done) in [
                ("Publish the launch checklist", "Marketing", true),
                ("Sketch the welcome screen", "Design", false),
                ("Test sign-in on mobile", "Engineering", false),
                ("Define the beta milestones", "Product", true),
                ("Invite the first five teams", "Product", false),
            ] {
                tx.execute(
                    "INSERT INTO tasks(owner,title,category,done) VALUES(?1,?2,?3,?4)",
                    params![owner, title, category, done],
                )?;
            }
            tx.commit()?;
            Ok(())
        }
        "logout" => ctx.logout(),
        "add" => {
            let owner = ctx.require_user()?.id;
            let task: Task = form.parse()?;
            let title = task_title(&task.title)?;
            if !matches!(
                task.category.as_str(),
                "Design" | "Product" | "Engineering" | "Marketing"
            ) {
                return Err(invalid("Pick a valid category."));
            }
            ctx.db.execute(
                "INSERT INTO tasks(owner,title,category) VALUES(?1,?2,?3)",
                params![owner, title, task.category],
            )?;
            Ok(())
        }
        "rename" => {
            let owner = ctx.require_user()?.id;
            let edit: Rename = form.parse()?;
            let title = task_title(&edit.title)?;
            let changed = ctx.db.execute(
                "UPDATE tasks SET title=?1 WHERE id=?2 AND owner=?3",
                params![title, edit.id, owner],
            )?;
            if changed != 1 {
                return Err(Error::Forbidden);
            }
            Ok(())
        }
        "toggle" | "delete" => {
            let owner = ctx.require_user()?.id;
            let task: Selection = form.parse()?;
            let sql = if name == "delete" {
                "DELETE FROM tasks WHERE id=?1 AND owner=?2"
            } else {
                "UPDATE tasks SET done=1-done WHERE id=?1 AND owner=?2"
            };
            if ctx.db.execute(sql, params![task.id, owner])? != 1 {
                return Err(Error::Forbidden);
            }
            Ok(())
        }
        _ => Err(Error::Forbidden),
    }
}
