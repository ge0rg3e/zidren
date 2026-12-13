use crate::app;
use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, json, rusqlite::params};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
    #[serde(default)]
    code: String,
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

pub fn load(ctx: &Context) -> Result<Data> {
    let Some(session) = ctx.auth().get_session()? else {
        return Ok(json!({
            "signed_in": false,
            "mail": ctx.mail_enabled(),
            "providers": ctx.auth().providers()
        }));
    };
    let tasks = app::tasks(ctx)?;
    let completed = tasks.iter().filter(|t| t["done"] == true).count();
    let total = tasks.len();
    Ok(json!({
        "signed_in": true,
        "mail": ctx.mail_enabled() && !session.guest,
        "verified": session.email_verified,
        "account": if session.guest { "Guest workspace" } else { &session.user.email },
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
                ctx.auth_mut().sign_in_email_with_code(&input.email, &input.password, &input.code)
            } else {
                ctx.auth_mut().sign_up_email(&input.email, &input.password)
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
        "logout" => ctx.auth_mut().sign_out(),
        "add" => {
            app::add(ctx, form.parse()?)?;
            Ok(())
        }
        "rename" => {
            let owner = ctx.require_user()?.id;
            let edit: Rename = form.parse()?;
            let title = app::task_title(&edit.title)?;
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
