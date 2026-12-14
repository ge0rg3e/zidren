use zidren_actions::{Result, Schedule, json};

pub fn schedule(plan: &mut Schedule) -> Result<()> {
    plan.job("sample", json!({"source": "Scheduler"})).every(30)
}
