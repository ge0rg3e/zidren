use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let search = ctx.query.get("q").unwrap_or_default().trim().to_lowercase();
    let tags = ctx.query.all("tag");
    let products = [
        ("Studio", "Private task boards for teams", "Productivity"),
        ("Ledger", "Track invoices and recurring revenue", "Finance"),
        ("Relay", "Follow up with customers", "Sales"),
        ("Minute", "Shared notes for team meetings", "Productivity"),
        ("Pocket", "Capture and approve expenses", "Finance"),
        ("Pilot", "Manage team leads and sales", "Sales"),
    ];
    let matches: Vec<_> = products
        .into_iter()
        .filter(|(_, _, tag)| tags.is_empty() || tags.iter().any(|t| t == tag))
        .filter(|(name, summary, _)| format!("{name} {summary}").to_lowercase().contains(&search))
        .map(|(name, summary, tag)| json!({"name":name, "summary":summary, "tag":tag}))
        .collect();
    let filters: Vec<_> = ["Productivity", "Finance", "Sales"]
        .into_iter()
        .map(|name| json!({"name":name, "selected":tags.iter().any(|tag| tag == name)}))
        .collect();
    Ok(json!({"products":matches, "count":matches.len(), "filters":filters}))
}
