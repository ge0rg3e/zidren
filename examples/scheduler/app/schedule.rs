use zidren_actions::{Result, Schedule, json};

pub fn schedule(plan: &mut Schedule) -> Result<()> {
    plan.job("heartbeat", json!({})).every(10)?;
    plan.job("report", json!({"range": "day"}))
        .key("daily")
        .daily_at("09:00")?;
    plan.job("report", json!({"range": "week"}))
        .key("weekly")
        .weekly_at(1, "09:00")
}
