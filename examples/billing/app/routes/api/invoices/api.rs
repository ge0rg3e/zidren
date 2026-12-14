use zidren_actions::{Context, InvoicePage, Result};

pub fn get(ctx: &Context) -> Result<InvoicePage> {
    ctx.stripe().invoices(10, ctx.query.get("after"))
}
