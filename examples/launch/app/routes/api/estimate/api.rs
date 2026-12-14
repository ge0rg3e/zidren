use serde::Serialize;
use zidren_actions::{Context, Data, Result, invalid, json};

#[derive(Serialize)]
pub struct Estimate {
    total: i64,
}

pub fn get(_: &Context) -> Result<Data> {
    Ok(json!({"price": 12, "plans": ["Starter", "Team", "Pro"]}))
}

pub fn call(_: &Context, seats: i64) -> Result<Estimate> {
    if !(1..=100).contains(&seats) {
        return Err(invalid("Choose 1 to 100 seats."));
    }
    Ok(Estimate { total: seats * 12 })
}
