//! Stripe Checkout, Billing Portal and webhook helpers.
//!
//! The secret key is read only on the server from STRIPE_SECRET_KEY. No Stripe
//! credential or customer lookup is exposed to the browser.
use super::{Context, Data, Error, Result};
use reqwest::blocking::Client;
use ring::hmac;
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

mod credits;
pub mod invoices;
pub mod merchant;
pub mod payments;

const API: &str = "https://api.stripe.com";

#[derive(Clone, Copy, Debug)]
pub enum StripeMode {
    Payment,
    Subscription,
}
impl StripeMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Payment => "payment",
            Self::Subscription => "subscription",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckoutSession {
    pub id: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortalSession {
    pub id: String,
    pub url: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Subscription {
    pub id: String,
    #[serde(default, skip_serializing)]
    customer: String,
    pub status: String,
    pub cancel_at_period_end: bool,
    pub items: SubscriptionItems,
    pub current_period_end: Option<i64>,
    pub trial_end: Option<i64>,
    pub cancel_at: Option<i64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubscriptionItems {
    pub data: Vec<SubscriptionItem>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SubscriptionItem {
    pub id: Option<String>,
    pub current_period_end: Option<i64>,
    pub price: StripePrice,
    pub quantity: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StripePrice {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq)]
enum Discount {
    Codes,
    Coupon(String),
    Promotion(String),
}

impl Discount {
    fn field(&self) -> (&'static str, &str) {
        match self {
            Self::Codes => ("allow_promotion_codes", "true"),
            Self::Coupon(id) => ("discounts[0][coupon]", id),
            Self::Promotion(id) => ("discounts[0][promotion_code]", id),
        }
    }

    fn from_rules(rules: &str, plans: &str, name: &str) -> Result<Option<Self>> {
        if rules.trim().is_empty() {
            return Ok(None);
        }
        let prices = catalog(plans)?;
        let mut seen = std::collections::BTreeSet::new();
        let bad = || Error::Internal("Invalid ZIDREN_STRIPE_DISCOUNTS.".into());
        let mut selected = None;
        for entry in rules.split(',').map(str::trim) {
            let (alias, rule) = entry.split_once('=').ok_or_else(bad)?;
            if !prices.contains_key(alias) || !seen.insert(alias) {
                return Err(bad());
            }
            let discount = if rule == "codes" {
                Self::Codes
            } else if let Some(id) = rule.strip_prefix("coupon:") {
                if id.is_empty()
                    || id.len() > 128
                    || !id
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
                {
                    return Err(bad());
                }
                Self::Coupon(id.to_owned())
            } else if let Some(id) = rule.strip_prefix("promotion:") {
                valid_id(id, "promo").map_err(|_| bad())?;
                Self::Promotion(id.to_owned())
            } else {
                return Err(bad());
            };
            if alias == name {
                selected = Some(discount);
            }
        }
        Ok(selected)
    }
}

#[derive(Clone)]
pub struct Stripe<'a> {
    discount: Option<Discount>,
    ctx: &'a Context,
    attempt: Option<String>,
    organization: Option<String>,
}

fn key() -> Result<String> {
    let key = std::env::var("STRIPE_SECRET_KEY")
        .map_err(|_| Error::Internal("Stripe is not configured.".into()))?;
    if !["sk_test_", "sk_live_", "rk_test_", "rk_live_"]
        .iter()
        .any(|prefix| key.starts_with(prefix))
        || key.len() < 16
        || !key.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
    {
        return Err(Error::Internal("Invalid STRIPE_SECRET_KEY.".into()));
    }
    Ok(key)
}

fn live(key: &str) -> bool {
    key.starts_with("sk_live_") || key.starts_with("rk_live_")
}

fn client() -> Result<&'static Client> {
    static CLIENT: std::sync::OnceLock<Client> = std::sync::OnceLock::new();
    if let Some(client) = CLIENT.get() {
        return Ok(client);
    }
    let built = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|_| Error::Internal("Stripe client unavailable.".into()))?;
    Ok(CLIENT.get_or_init(|| built))
}

impl<'a> Stripe<'a> {
    pub(crate) fn new(ctx: &'a Context) -> Self {
        Self {
            ctx,
            discount: None,
            attempt: None,
            organization: None,
        }
    }

    /// Reuse a unique operation identifier when retrying the same POST.
    pub fn idempotency_key(mut self, attempt: &str) -> Result<Self> {
        if attempt.trim().is_empty() || attempt.len() > 255 {
            return Err(super::invalid("Invalid payment attempt."));
        }
        self.attempt = Some(attempt.to_owned());
        Ok(self)
    }

    fn call<T: for<'de> Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        path: &str,
        fields: &[(&str, &str)],
        attempt: Option<&str>,
    ) -> Result<T> {
        let scope = if method == reqwest::Method::POST {
            let attempt = attempt
                .or(self.attempt.as_deref())
                .map(str::to_owned)
                .unwrap_or_else(super::auth::random_token);
            let id = self.ctx.require_user()?.id;
            Some(match &self.organization {
                Some(org) => super::digest(&format!("org:{org}:{path}:{attempt}")),
                None => super::digest(&format!("{id}:{path}:{attempt}")),
            })
        } else {
            None
        };
        self.request(method, path, fields, scope.as_deref())
    }

    fn request<T: for<'de> Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        path: &str,
        fields: &[(&str, &str)],
        scope: Option<&str>,
    ) -> Result<T> {
        let key = key()?;
        // The local protocol fixture can never receive a real credential.
        let base = if cfg!(debug_assertions) && key == "sk_test_zidren_local" {
            let port = std::env::var("ZIDREN_STRIPE_TEST_PORT")
                .ok()
                .and_then(|v| v.parse::<u16>().ok())
                .ok_or_else(|| Error::Internal("Missing Stripe fixture port.".into()))?;
            format!("http://127.0.0.1:{port}")
        } else {
            API.to_owned()
        };
        let mut request = client()?
            .request(method.clone(), format!("{base}{path}"))
            .bearer_auth(key);
        if method == reqwest::Method::POST {
            let scope = scope.ok_or(Error::Forbidden)?;
            request = request
                .header("Idempotency-Key", format!("zidren-{scope}"))
                .form(fields);
        } else {
            request = request.query(fields);
        }
        let response = request
            .send()
            .map_err(|_| Error::Internal("Stripe request failed.".into()))?;
        if !response.status().is_success() {
            // Provider error bodies can include private request fields.
            return Err(Error::Internal(format!(
                "Stripe returned HTTP {}.",
                response.status().as_u16()
            )));
        }
        serde_json::from_reader(response)
            .map_err(|_| Error::Internal("Invalid Stripe response.".into()))
    }

    /// Select a specific active organization. Only its current owner may manage billing.
    pub fn organization(mut self, id: &str) -> Result<Self> {
        self.organization = Some(id.to_owned());
        self.authorize(true)?;
        Ok(self)
    }

    fn authorize(&self, manage: bool) -> Result<i64> {
        let id = self.ctx.require_user()?.id;
        if self.ctx.is_guest()? {
            return Err(Error::Forbidden);
        }
        if let Some(org) = &self.organization {
            let active = self
                .ctx
                .auth()
                .active_organization()?
                .ok_or(Error::Forbidden)?;
            if &active.id != org || (manage && active.role != super::organizations::Role::Owner) {
                return Err(Error::Forbidden);
            }
        } else if !self.ctx.identity().query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id=?2 AND expires>unixepoch())",
            (super::digest(&self.ctx.token),id), |r|r.get::<_,bool>(0))? {
            return Err(Error::Forbidden);
        }
        Ok(id)
    }

    fn existing_customer(&self, manage: bool) -> Result<Option<String>> {
        let user = self.authorize(manage)?;
        let mode = i64::from(live(&key()?));
        let db = self.ctx.identity();
        let customer = if let Some(org) = &self.organization {
            db.query_row(
                "SELECT customer_id FROM zidren_stripe_organizations WHERE organization_id=?1 AND live=?2 AND customer_id IS NOT NULL",
                (org,mode), |row| row.get::<_,String>(0)).optional()?
        } else {
            db.query_row(
                "SELECT customer_id FROM zidren_stripe_customers WHERE user_id=?1 AND live=?2 AND customer_id IS NOT NULL",
                (user,mode), |row| row.get::<_,String>(0)).optional()?
        };
        if let Some(id) = &customer {
            valid_id(id, "cus")?;
        }
        Ok(customer)
    }

    fn customer(&self) -> Result<String> {
        if let Some(id) = self.existing_customer(true)? {
            return Ok(id);
        }
        let user = self.authorize(true)?;
        let mode = i64::from(live(&key()?));
        let db = self.ctx.identity();
        // Keep one stable customer creation key across concurrent requests, owner changes and retries.
        let (attempt, field, value, update): (String, _, _, _) = if let Some(org) =
            &self.organization
        {
            db.execute("INSERT OR IGNORE INTO zidren_stripe_organizations(organization_id,live,request_key) VALUES(?1,?2,?3)",
                (org,mode,super::auth::random_token()))?;
            let attempt=db.query_row("SELECT request_key FROM zidren_stripe_organizations WHERE organization_id=?1 AND live=?2",
                (org,mode),|r|r.get(0))?;
            (
                attempt,
                "metadata[organization_id]",
                org.clone(),
                "UPDATE zidren_stripe_organizations SET customer_id=?1 WHERE request_key=?2 AND customer_id IS NULL",
            )
        } else {
            db.execute("INSERT OR IGNORE INTO zidren_stripe_customers(user_id,live,request_key) VALUES(?1,?2,?3)",
                (user,mode,super::auth::random_token()))?;
            let attempt = db.query_row(
                "SELECT request_key FROM zidren_stripe_customers WHERE user_id=?1 AND live=?2",
                (user, mode),
                |r| r.get(0),
            )?;
            (
                attempt,
                "metadata[user_id]",
                user.to_string(),
                "UPDATE zidren_stripe_customers SET customer_id=?1 WHERE request_key=?2 AND customer_id IS NULL",
            )
        };
        #[derive(Deserialize)]
        struct Customer {
            id: String,
        }
        let customer: Customer = self.call(
            reqwest::Method::POST,
            "/v1/customers",
            &[(field, &value)],
            Some(&attempt),
        )?;
        valid_id(&customer.id, "cus")?;
        db.execute(update, (&customer.id, attempt))?;
        self.existing_customer(true)?.ok_or(Error::Forbidden)
    }

    pub fn checkout(
        &self,
        price_id: &str,
        mode: StripeMode,
        quantity: u64,
        success_url: &str,
        cancel_url: &str,
    ) -> Result<CheckoutSession> {
        valid_id(price_id, "price")?;
        valid_url(success_url)?;
        valid_url(cancel_url)?;
        if !(1..=10_000).contains(&quantity) {
            return Err(super::invalid("Choose a quantity between 1 and 10000."));
        }
        let session: CheckoutSession = self.checkout_request(
            price_id,
            mode,
            quantity,
            success_url,
            cancel_url,
            &self.customer()?,
        )?;
        valid_url(&session.url)?;
        Ok(session)
    }

    fn checkout_request<T: for<'de> Deserialize<'de>>(
        &self,
        price_id: &str,
        mode: StripeMode,
        quantity: u64,
        success_url: &str,
        cancel_url: &str,
        customer: &str,
    ) -> Result<T> {
        self.checkout_call(
            &[
                ("mode", mode.as_str()),
                ("line_items[0][price]", price_id),
                ("line_items[0][quantity]", &quantity.to_string()),
                ("success_url", success_url),
                ("cancel_url", cancel_url),
                ("customer", customer),
            ],
            None,
        )
    }

    fn checkout_call<T: for<'de> Deserialize<'de>>(
        &self,
        fields: &[(&str, &str)],
        attempt: Option<&str>,
    ) -> Result<T> {
        let mut params = fields.to_vec();
        if let Some(discount) = &self.discount {
            params.push(discount.field());
        }
        self.call(
            reqwest::Method::POST,
            "/v1/checkout/sessions",
            &params,
            attempt,
        )
    }

    pub fn portal(&self, return_url: &str) -> Result<PortalSession> {
        valid_url(return_url)?;
        let session: PortalSession = self.call(
            reqwest::Method::POST,
            "/v1/billing_portal/sessions",
            &[("customer", &self.customer()?), ("return_url", return_url)],
            None,
        )?;
        valid_url(&session.url)?;
        Ok(session)
    }

    pub fn subscriptions(&self) -> Result<Vec<Subscription>> {
        let Some(customer) = self.existing_customer(true)? else {
            return Ok(vec![]);
        };
        self.sync_customer(&customer)
    }

    fn fetch_subscriptions(&self, customer: &str) -> Result<Vec<Subscription>> {
        #[derive(Deserialize)]
        struct List {
            data: Vec<Subscription>,
            has_more: bool,
        }
        let mut subscriptions: Vec<Subscription> = vec![];
        loop {
            let mut query = vec![("customer", customer), ("status", "all"), ("limit", "100")];
            if let Some(last) = subscriptions.last() {
                query.push(("starting_after", last.id.as_str()));
            }
            let list: List = self.call(reqwest::Method::GET, "/v1/subscriptions", &query, None)?;
            if list.data.iter().any(|s| s.customer != customer) {
                return Err(Error::Forbidden);
            }
            if list.has_more
                && (list.data.is_empty()
                    || list.data.last().map(|s| &s.id) == subscriptions.last().map(|s| &s.id))
            {
                return Err(Error::Internal("Invalid Stripe pagination.".into()));
            }
            subscriptions.extend(list.data);
            if !list.has_more {
                return Ok(subscriptions);
            }
        }
    }

    pub fn cancel_subscription(&self, id: &str, at_period_end: bool) -> Result<Subscription> {
        self.update_subscription(id, if at_period_end { Some("true") } else { None })
    }

    pub fn restore_subscription(&self, id: &str) -> Result<Subscription> {
        self.update_subscription(id, Some("false"))
    }

    fn owned_subscription(&self, id: &str) -> Result<Subscription> {
        valid_id(id, "sub")?;
        let customer = self.existing_customer(true)?.ok_or(Error::Forbidden)?;
        let path = format!("/v1/subscriptions/{id}");
        let current: Subscription = self.call(reqwest::Method::GET, &path, &[], None)?;
        if current.customer != customer || current.id != id {
            return Err(Error::Forbidden);
        }
        Ok(current)
    }

    fn update_subscription(&self, id: &str, end: Option<&str>) -> Result<Subscription> {
        let customer = self.owned_subscription(id)?.customer;
        let path = format!("/v1/subscriptions/{id}");
        let updated: Subscription = match end {
            Some(value) => self.call(
                reqwest::Method::POST,
                &path,
                &[("cancel_at_period_end", value)],
                None,
            ),
            None => self.call(reqwest::Method::DELETE, &path, &[], None),
        }?;
        self.sync_customer(&customer)?;
        Ok(updated)
    }
}

fn configured(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| Error::Internal(format!("Missing {name}.")))
}

fn catalog(settings: &str) -> Result<std::collections::BTreeMap<&str, (StripeMode, &str)>> {
    let invalid = || Error::Internal("Invalid ZIDREN_STRIPE_PLANS.".into());
    let mut plans = std::collections::BTreeMap::new();
    let mut recurring = std::collections::BTreeSet::new();
    for spec in settings.split(',').map(str::trim) {
        let mut parts = spec.split(':');
        let Some(alias) = parts.next() else {
            return Err(invalid());
        };
        if alias.is_empty()
            || !alias
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        {
            return Err(invalid());
        }
        let mode = match parts.next() {
            Some("payment") => StripeMode::Payment,
            Some("subscription") => StripeMode::Subscription,
            _ => return Err(invalid()),
        };
        let price = parts.next().ok_or_else(invalid)?;
        valid_id(price, "price").map_err(|_| invalid())?;
        if (matches!(mode, StripeMode::Subscription) && !recurring.insert(price))
            || parts.next().is_some()
            || plans.insert(alias, (mode, price)).is_some()
        {
            return Err(invalid());
        }
    }
    Ok(plans)
}

fn plan(settings: &str, name: &str) -> Result<(StripeMode, String)> {
    catalog(settings)?
        .get(name)
        .map(|(mode, id)| (*mode, id.to_string()))
        .ok_or_else(|| super::invalid("Unknown payment plan."))
}

impl Stripe<'_> {
    /// Start hosted checkout using only a server-configured plan alias.
    pub fn checkout_plan(&self, name: &str) -> Result<CheckoutSession> {
        let plans = configured("ZIDREN_STRIPE_PLANS")?;
        let rules = match std::env::var("ZIDREN_STRIPE_DISCOUNTS") {
            Ok(value) => value,
            Err(std::env::VarError::NotPresent) => String::new(),
            Err(_) => return Err(Error::Internal("Invalid ZIDREN_STRIPE_DISCOUNTS.".into())),
        };
        let mut checkout = self.clone();
        checkout.discount = Discount::from_rules(&rules, &plans, name)?;
        checkout.start_plan(&plans, name)
    }

    fn start_plan(&self, plans: &str, name: &str) -> Result<CheckoutSession> {
        let (mode, price) = plan(plans, name)?;
        let back = configured("ZIDREN_STRIPE_RETURN_URL")?;
        let success = std::env::var("ZIDREN_STRIPE_SUCCESS_URL").unwrap_or_else(|_| back.clone());
        if matches!(mode, StripeMode::Subscription) {
            let days = payments::trial_days(
                &std::env::var("ZIDREN_STRIPE_TRIALS").unwrap_or_default(),
                plans,
                name,
            )?;
            let checked_at = payments::now()?;
            let history = self.subscriptions()?;
            if history
                .iter()
                .any(|s| !matches!(s.status.as_str(), "canceled" | "incomplete_expired"))
            {
                return Err(super::invalid(
                    "Manage your existing subscription in the billing portal.",
                ));
            }
            if history.is_empty()
                && let Some(days) = days
            {
                return self.trial_checkout(&price, days, &success, &back, checked_at);
            }
        }
        if let Some(credits) = credits::pack_size(plans, name)? {
            return self.credit_checkout(&price, credits, &success, &back);
        }
        self.checkout(&price, mode, 1, &success, &back)
    }

    /// Open a hosted confirmation page. The portal controls proration and payment.
    pub fn change_plan(&self, id: &str, name: &str) -> Result<PortalSession> {
        let (mode, price) = plan(&configured("ZIDREN_STRIPE_PLANS")?, name)?;
        if !matches!(mode, StripeMode::Subscription) {
            return Err(super::invalid("Choose a recurring plan."));
        }
        let back = configured("ZIDREN_STRIPE_RETURN_URL")?;
        valid_url(&back)?;
        let current = self.owned_subscription(id)?;
        let unsupported = || super::invalid("Manage this subscription in the billing portal.");
        let [item] = current.items.data.as_slice() else {
            return Err(unsupported());
        };
        if !matches!(current.status.as_str(), "active" | "trialing")
            || current.cancel_at_period_end
            || current.cancel_at.is_some()
            || item.price.id == price
        {
            return Err(unsupported());
        }
        let item_id = item.id.as_deref().ok_or_else(unsupported)?;
        valid_id(item_id, "si")?;
        let quantity = item.quantity.filter(|q| *q > 0).ok_or_else(unsupported)?;
        let session: PortalSession = self.call(
            reqwest::Method::POST,
            "/v1/billing_portal/sessions",
            &[
                ("customer", &current.customer),
                ("return_url", &back),
                ("flow_data[type]", "subscription_update_confirm"),
                ("flow_data[subscription_update_confirm][subscription]", id),
                (
                    "flow_data[subscription_update_confirm][items][0][id]",
                    item_id,
                ),
                (
                    "flow_data[subscription_update_confirm][items][0][price]",
                    &price,
                ),
                (
                    "flow_data[subscription_update_confirm][items][0][quantity]",
                    &quantity.to_string(),
                ),
            ],
            None,
        )?;
        valid_url(&session.url)?;
        Ok(session)
    }

    pub fn billing_portal(&self) -> Result<PortalSession> {
        self.portal(&configured("ZIDREN_STRIPE_RETURN_URL")?)
    }
}

pub(super) fn submit(ctx: &Context, action: &str, form: &super::Form) -> Result<Option<String>> {
    let user = ctx.require_user()?;
    let field = |name| {
        form.get(name)?
            .ok_or_else(|| super::invalid("Missing payment field."))
    };
    let attempt = field("_attempt")?;
    if attempt.len() != 64 || !attempt.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(super::invalid("Invalid payment attempt."));
    }
    let target = match action {
        "stripe.checkout" | "stripe.change_plan" => field("plan")?,
        "stripe.portal" => "",
        "stripe.invoice" | "stripe.invoice_pdf" => field("invoice")?,
        "stripe.cancel" | "stripe.restore" => field("subscription")?,
        _ => return Err(Error::Forbidden),
    };
    let mut operation = format!("{attempt}:{action}:{target}");
    if action == "stripe.change_plan" {
        operation.push(':');
        operation.push_str(field("subscription")?);
    }
    ctx.limit(&format!("billing:{action}:{}", user.id))?;
    let stripe = ctx.stripe().idempotency_key(&super::digest(&operation))?;
    let (url, host) = match action {
        "stripe.checkout" => (stripe.checkout_plan(target)?.url, "checkout.stripe.com"),
        "stripe.change_plan" => (
            stripe.change_plan(field("subscription")?, target)?.url,
            "billing.stripe.com",
        ),
        "stripe.invoice" => return stripe.invoice_url(target).map(Some),
        "stripe.invoice_pdf" => return stripe.invoice_pdf(target).map(Some),
        "stripe.portal" => (stripe.billing_portal()?.url, "billing.stripe.com"),
        "stripe.cancel" => {
            stripe.cancel_subscription(target, true)?;
            return Ok(None);
        }
        "stripe.restore" => {
            stripe.restore_subscription(target)?;
            return Ok(None);
        }
        _ => return Err(Error::Forbidden),
    };
    let parsed =
        url::Url::parse(&url).map_err(|_| Error::Internal("Invalid Stripe URL.".into()))?;
    if parsed.scheme() != "https" || parsed.host_str() != Some(host) || parsed.port().is_some() {
        return Err(Error::Internal("Unexpected Stripe destination.".into()));
    }
    Ok(Some(parsed.into()))
}

fn valid_id(value: &str, prefix: &str) -> Result<()> {
    if !value.starts_with(&format!("{prefix}_"))
        || value.len() <= prefix.len() + 1
        || value.len() > 128
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(super::invalid("Invalid Stripe identifier."));
    }
    Ok(())
}

fn valid_url(value: &str) -> Result<()> {
    let url =
        url::Url::parse(value).map_err(|_| super::invalid("Invalid payment redirect URL."))?;
    if !url.username().is_empty()
        || url.password().is_some()
        || !url.has_host()
        || !(url.scheme() == "https"
            || (url.scheme() == "http"
                && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))))
    {
        return Err(super::invalid("Payment redirect URLs must use HTTPS."));
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize)]
pub struct StripeEvent {
    pub id: String,
    #[serde(rename = "type")]
    pub event_type: String,
    pub data: StripeEventData,
    pub livemode: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct StripeEventData {
    pub object: Data,
}

impl Stripe<'_> {
    /// Verify a snapshot event against the exact bytes received from Stripe.
    pub fn verify_webhook(body: &[u8], signature: &str) -> Result<StripeEvent> {
        let secret = std::env::var("STRIPE_WEBHOOK_SECRET")
            .ok()
            .filter(|s| {
                s.starts_with("whsec_") && s.len() > 6 && !s.chars().any(char::is_whitespace)
            })
            .ok_or_else(|| Error::Internal("Stripe webhook signing is not configured.".into()))?;
        verify_signature(body, signature, &secret)?;
        let event: StripeEvent =
            serde_json::from_slice(body).map_err(|_| super::invalid("Invalid Stripe event."))?;
        valid_id(&event.id, "evt")?;
        if event.livemode != live(&key()?) {
            return Err(Error::Forbidden);
        }
        Ok(event)
    }
}

impl StripeEvent {
    /// Resolve a signed customer reference through Zidren's own identity mapping.
    pub fn user_id(&self, ctx: &Context) -> Result<Option<i64>> {
        let Some(id) = self.billing_customer(ctx)? else {
            return Ok(None);
        };
        valid_id(&id, "cus")?;
        Ok(ctx
            .identity()
            .query_row(
                "SELECT user_id FROM zidren_stripe_customers WHERE customer_id=?1 AND live=?2",
                (id, i64::from(self.livemode)),
                |row| row.get(0),
            )
            .optional()?)
    }

    pub(super) fn dispatch(
        self,
        ctx: &Context,
        handler: fn(&Context, Self) -> Result<Data>,
    ) -> Result<Data> {
        let db = ctx.identity();
        let id = self.id.clone();
        let claim = super::auth::random_token();
        // Claim atomically without holding the identity lock during application code.
        // A crash leaves a lease that another delivery can reclaim after five minutes.
        let inserted = db.execute(
            "INSERT OR IGNORE INTO zidren_stripe_events(event_id,claim,started,completed)
             VALUES(?1,?2,unixepoch(),0)",
            (&id, &claim),
        )?;
        if inserted == 0
            && db.execute(
                "UPDATE zidren_stripe_events SET claim=?2,started=unixepoch()
             WHERE event_id=?1 AND completed=0 AND started<unixepoch()-300",
                (&id, &claim),
            )? == 0
        {
            let done: bool = db.query_row(
                "SELECT completed FROM zidren_stripe_events WHERE event_id=?1",
                [&id],
                |row| row.get(0),
            )?;
            if done {
                return Ok(super::json!({"received":true,"duplicate":true}));
            }
            return Err(Error::Internal("Stripe event in progress.".into()));
        }
        let result = self.reconcile(ctx).and_then(|_| handler(ctx, self));
        if result.is_err() {
            db.execute(
                "DELETE FROM zidren_stripe_events WHERE event_id=?1 AND claim=?2",
                (&id, &claim),
            )?;
            return Err(Error::Internal("Stripe webhook handler failed.".into()));
        }
        if db.execute(
            "UPDATE zidren_stripe_events SET completed=1 WHERE event_id=?1 AND claim=?2",
            (&id, &claim),
        )? != 1
        {
            return Err(Error::Internal("Stripe event lease expired.".into()));
        }
        result
    }
}

fn verify_signature(body: &[u8], signature: &str, secret: &str) -> Result<()> {
    let mut timestamp = None;
    let mut valid = Vec::new();
    for part in signature.split(',').map(str::trim) {
        if let Some(value) = part.strip_prefix("t=") {
            if timestamp.is_some() || !value.bytes().all(|c| c.is_ascii_digit()) {
                return Err(super::invalid("Invalid Stripe timestamp."));
            }
            timestamp = Some(
                value
                    .parse::<u64>()
                    .map_err(|_| super::invalid("Invalid Stripe timestamp."))?,
            );
        } else if let Some(value) = part.strip_prefix("v1=") {
            valid.push(value);
        }
    }
    let timestamp = timestamp.ok_or_else(|| super::invalid("Invalid Stripe signature."))?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Internal("System clock is invalid.".into()))?
        .as_secs();
    if now.abs_diff(timestamp) > 300 || valid.is_empty() {
        return Err(super::invalid("Expired Stripe signature."));
    }
    let mut signed = format!("{timestamp}.").into_bytes();
    signed.extend_from_slice(body);
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    if !valid.iter().any(|value| {
        data_encoding::HEXLOWER
            .decode(value.as_bytes())
            .ok()
            .is_some_and(|bytes| hmac::verify(&key, &signed, &bytes).is_ok())
    }) {
        return Err(super::invalid("Invalid Stripe signature."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verifies_timestamped_signatures_and_rejects_stale_requests() {
        let body = br#"{"id":"evt_test","type":"checkout.session.completed","livemode":false,"data":{"object":{"id":"cs_test"}}}"#;
        let secret = "whsec_test_secret";
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let signed = format!("{timestamp}.{}", String::from_utf8_lossy(body));
        let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
        let tag = hmac::sign(&key, signed.as_bytes());
        let signature = format!(
            "t={timestamp},v1={}",
            data_encoding::HEXLOWER.encode(tag.as_ref())
        );
        verify_signature(body, &signature, secret).unwrap();
        verify_signature(body, &format!("v1=00, {signature}"), secret).unwrap();
        assert!(verify_signature(body, &format!("t=1,{signature}"), secret).is_err());
        assert!(verify_signature(body, "t=18446744073709551615,v1=00", secret).is_err());
        assert!(verify_signature(body, &format!("t={},v1=00", timestamp - 301), secret).is_err());
        let changed = String::from_utf8_lossy(body).replace("evt_test", "evt_other");
        assert!(verify_signature(changed.as_bytes(), &signature, secret).is_err());
    }

    #[test]
    fn discounts_are_exclusive_and_scoped_to_known_plans() {
        let plans = "pro:subscription:price_P,pack:payment:price_X";
        let rules = "pro=codes,pack=coupon:launch-25";
        let parse = |s, alias| Discount::from_rules(s, plans, alias);
        assert_eq!(parse(rules, "pro").unwrap(), Some(Discount::Codes));
        assert_eq!(
            parse(rules, "pack").unwrap().unwrap().field(),
            ("discounts[0][coupon]", "launch-25")
        );
        assert_eq!(
            parse("pro=promotion:promo_ID", "pro")
                .unwrap()
                .unwrap()
                .field(),
            ("discounts[0][promotion_code]", "promo_ID")
        );
        assert_eq!(parse("pro=codes", "pack").unwrap(), None);
        for bad in [
            "missing=codes",
            "pro=codes,pro=coupon:foo",
            "pro=promotion:SAVE",
            "pack=coupon:",
            "pack=coupon:a/b",
            "pro=true",
        ] {
            assert!(parse(bad, "pro").is_err());
        }
    }

    #[test]
    fn plans_are_explicit_and_unambiguous() {
        let settings = "pro:subscription:price_P, pack:payment:price_X";
        assert!(matches!(
            plan(settings, "pro"),
            Ok((StripeMode::Subscription, _))
        ));
        assert!(matches!(
            plan(settings, "pack"),
            Ok((StripeMode::Payment, _))
        ));
        assert!(plan(settings, "price_P").is_err());
        assert!(plan("x:payment:price_A,x:payment:price_B", "x").is_err());
        assert!(plan("x:subscription:price_A,y:subscription:price_A", "x").is_err());
        assert!(plan("x:payment:bad", "x").is_err());
    }

    #[test]
    fn validates_ids_and_redirects_before_remote_requests() {
        assert!(valid_id("price_test", "price").is_ok());
        assert!(valid_id("sub_test", "sub").is_ok());
        assert!(valid_id("cus_test", "price").is_err());
        assert!(valid_id("price_test/other", "price").is_err());
        assert!(valid_url("https://example.com/success").is_ok());
        assert!(valid_url("http://example.com/success").is_err());
        assert!(valid_url("http://localhost:3000/success").is_ok());
    }
}
