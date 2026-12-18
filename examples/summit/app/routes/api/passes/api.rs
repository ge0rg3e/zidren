use serde::Serialize;
use zidren_actions::{HttpContext, Result, invalid};

#[derive(Serialize)]
pub struct Quote {
    total: i64,
    discount: i64,
}

pub fn call(_: &HttpContext, passes: i64, workshop: bool) -> Result<Quote> {
    if !(1..=12).contains(&passes) {
        return Err(invalid("Choose 1 to 12 passes."));
    }
    let discount = if passes >= 4 { passes * 10 } else { 0 };
    let price = if workshop { 105 } else { 80 };
    Ok(Quote {
        total: passes * price - discount,
        discount,
    })
}
