use serde::Serialize;
use zidren_actions::{Context, Result, invalid};

#[derive(Serialize)]
pub struct Person {
    id: i64,
    name: &'static str,
    team: &'static str,
}

pub fn get(ctx: &Context) -> Result<Vec<Person>> {
    let query = ctx.query.get("q").unwrap_or_default().trim().to_lowercase();
    if query.chars().count() > 40 {
        return Err(invalid("Use up to 40 characters."));
    }
    let people = [
        (1, "Ada Kim", "Design"),
        (2, "Leon Rossi", "Engineering"),
        (3, "Mira Chen", "Marketing"),
        (4, "Noah Silva", "Engineering"),
    ];
    Ok(people
        .into_iter()
        .filter(|(_, name, team)| {
            name.to_lowercase().contains(&query) || team.to_lowercase().contains(&query)
        })
        .map(|(id, name, team)| Person { id, name, team })
        .collect())
}
