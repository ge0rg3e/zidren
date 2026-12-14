use super::*;
use crate::invalid;

// Never serialize the raw response. It contains customer information and private links.
#[derive(Deserialize)]
struct Record {
    id: String,
    customer: String,
    livemode: bool,
    status: String,
    number: Option<String>,
    created: i64,
    currency: String,
    total: i64,
    amount_paid: i64,
    amount_remaining: i64,
    hosted_invoice_url: Option<String>,
    invoice_pdf: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Invoice {
    pub id: String,
    pub number: Option<String>,
    pub status: String,
    pub created: i64,
    pub currency: String,
    pub total: i64,
    pub amount_paid: i64,
    pub amount_remaining: i64,
    pub formatted_total: String,
    pub can_open: bool,
    pub can_download: bool,
}

#[derive(Debug, Default, Serialize)]
pub struct InvoicePage {
    pub data: Vec<Invoice>,
    pub next: Option<String>,
}

impl Record {
    fn check(&self, customer: &str, mode: bool) -> Result<()> {
        if self.customer != customer || self.livemode != mode {
            return Err(Error::Forbidden);
        }
        valid_id(&self.id, "in")
    }

    fn finalized(&self) -> bool {
        matches!(
            self.status.as_str(),
            "open" | "paid" | "void" | "uncollectible"
        )
    }

    fn summary(self) -> Invoice {
        Invoice {
            id: self.id,
            number: self.number,
            status: self.status,
            created: self.created,
            formatted_total: format_total(self.total, &self.currency),
            currency: self.currency,
            total: self.total,
            amount_paid: self.amount_paid,
            amount_remaining: self.amount_remaining,
            can_open: destination(self.hosted_invoice_url.as_deref()).is_ok(),
            can_download: destination(self.invoice_pdf.as_deref()).is_ok(),
        }
    }
}

// Stripe uses two decimal places for ISK and UGX for backwards compatibility.
fn format_total(total: i64, currency: &str) -> String {
    let code = currency.to_ascii_uppercase();
    let digits = match code.as_str() {
        "BIF" | "CLP" | "DJF" | "GNF" | "JPY" | "KMF" | "KRW" | "MGA" | "PYG" | "RWF" | "VND"
        | "VUV" | "XAF" | "XOF" | "XPF" => 0,
        "BHD" | "JOD" | "KWD" | "OMR" | "TND" => 3,
        _ => 2,
    };
    if digits == 0 {
        return format!("{total} {code}");
    }
    let scale = 10_u64.pow(digits);
    let sign = if total < 0 { "-" } else { "" };
    let n = total.unsigned_abs();
    format!(
        "{sign}{}.{:0width$} {code}",
        n / scale,
        n % scale,
        width = digits as usize
    )
}

fn destination(link: Option<&str>) -> Result<String> {
    let unavailable = || invalid("Invoice link unavailable.");
    let url = url::Url::parse(link.ok_or_else(unavailable)?).map_err(|_| unavailable())?;
    if url.scheme() != "https"
        || url.host_str() != Some("invoice.stripe.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(unavailable());
    }
    Ok(url.into())
}

impl Stripe<'_> {
    fn owned_invoice(&self, customer: &str, id: &str) -> Result<Record> {
        valid_id(id, "in")?;
        let record: Record = self.call(
            reqwest::Method::GET,
            &format!("/v1/invoices/{id}"),
            &[],
            None,
        )?;
        record.check(customer, live(&key()?))?;
        if record.id != id || !record.finalized() {
            return Err(Error::Forbidden);
        }
        Ok(record)
    }

    /// Fetch finalized invoices, newest first. Pass the previous page's next ID.
    pub fn invoices(&self, limit: u8, after: Option<&str>) -> Result<InvoicePage> {
        if !(1..=100).contains(&limit) {
            return Err(invalid("Choose an invoice limit between 1 and 100."));
        }
        let Some(customer) = self.existing_customer(true)? else {
            return Ok(InvoicePage::default());
        };
        if let Some(id) = after {
            self.owned_invoice(&customer, id)?;
        }
        #[derive(Deserialize)]
        struct List {
            data: Vec<Record>,
            has_more: bool,
        }
        let mode = live(&key()?);
        let mut page = InvoicePage::default();
        let mut cursor = after.map(str::to_owned);
        let size = limit.to_string();
        // Bound scans across runs of drafts and never expose a draft as a cursor.
        for _ in 0..5 {
            let mut query = vec![("customer", customer.as_str()), ("limit", size.as_str())];
            if let Some(id) = &cursor {
                query.push(("starting_after", id));
            }
            let list: List = self.call(reqwest::Method::GET, "/v1/invoices", &query, None)?;
            let last = list.data.last().map(|r| r.id.clone());
            if list.has_more && (last.is_none() || last == cursor) {
                return Err(Error::Internal("Invalid Stripe invoice pagination.".into()));
            }
            for record in list.data {
                record.check(&customer, mode)?;
                if record.finalized() {
                    page.data.push(record.summary());
                }
            }
            if !list.has_more || !page.data.is_empty() {
                if list.has_more {
                    page.next = page.data.last().map(|r| r.id.clone());
                }
                return Ok(page);
            }
            cursor = last;
        }
        Err(Error::Internal(
            "Too many draft invoices. Increase the page size.".into(),
        ))
    }

    pub fn invoice_url(&self, id: &str) -> Result<String> {
        let customer = self.existing_customer(true)?.ok_or(Error::Forbidden)?;
        destination(
            self.owned_invoice(&customer, id)?
                .hosted_invoice_url
                .as_deref(),
        )
    }

    pub fn invoice_pdf(&self, id: &str) -> Result<String> {
        let customer = self.existing_customer(true)?.ok_or(Error::Forbidden)?;
        destination(self.owned_invoice(&customer, id)?.invoice_pdf.as_deref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn amounts_preserve_precision_and_currency_units() {
        assert_eq!(format_total(2500, "ron"), "25.00 RON");
        assert_eq!(format_total(-1, "eur"), "-0.01 EUR");
        assert_eq!(format_total(350, "jpy"), "350 JPY");
        assert_eq!(format_total(1200, "kwd"), "1.200 KWD");
        assert_eq!(format_total(10000, "ugx"), "100.00 UGX");
        assert_eq!(format_total(i64::MIN, "usd"), "-92233720368547758.08 USD");
    }

    #[test]
    fn invoice_links_require_the_exact_stripe_origin() {
        assert!(destination(None).is_err());
        assert!(destination(Some("https://invoice.stripe.com/i/demo")).is_ok());
        for url in [
            "http://invoice.stripe.com/",
            "https://invoice.stripe.com.example.org/",
            "https://example.org@invoice.stripe.com/",
            "https://invoice.stripe.com:8080/",
            "https://invoice.stripe.com@example.org/",
        ] {
            assert!(destination(Some(url)).is_err());
        }
    }
}
