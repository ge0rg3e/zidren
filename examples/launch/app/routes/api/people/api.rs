use zidren_actions::{Context, Data, Result, invalid, json};

pub fn get(ctx: &Context) -> Result<Data> {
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
    let matches: Vec<_> = people
        .into_iter()
        .filter(|(_, name, team)| {
            name.to_lowercase().contains(&query) || team.to_lowercase().contains(&query)
        })
        .map(|(id, name, team)| json!({ "id": id, "name": name, "team": team }))
        .collect();
    Ok(json!(matches))
}
