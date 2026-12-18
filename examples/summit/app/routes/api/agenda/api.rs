use serde::Serialize;
use zidren_actions::{HttpContext, Result, invalid};

#[derive(Serialize)]
pub struct Talk {
    time: &'static str,
    title: &'static str,
    speaker: &'static str,
    room: &'static str,
    url: String,
}

pub fn get(ctx: &HttpContext) -> Result<Vec<Talk>> {
    let query = ctx.query.get("q").unwrap_or_default().trim().to_lowercase();
    if query.chars().count() > 60 {
        return Err(invalid("Use up to 60 characters."));
    }
    let schedule = [
        ("09:30", "Rust at the edge", "Ana Pop", "Hall"),
        ("10:45", "Designing for motion", "Nora Kim", "Studio"),
        ("12:00", "Type & identity", "René André", "Studio"),
        ("14:00", "Fast interfaces in Rust", "Maya Singh", "Hall"),
        ("15:30", "The accessible web", "Sam Blake", "Hall"),
    ];
    Ok(schedule
        .into_iter()
        .filter(|(_, title, speaker, room)| {
            [title, speaker, room]
                .iter()
                .any(|field| field.to_lowercase().contains(&query))
        })
        .map(|(time, title, speaker, room)| Talk {
            time,
            title,
            speaker,
            room,
            url: format!("/rooms/{}", room.to_lowercase()),
        })
        .collect())
}
