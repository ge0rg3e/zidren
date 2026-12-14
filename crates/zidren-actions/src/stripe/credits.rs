//! Fixed one-time credit packs. Checkout terms are frozen before redirecting.
use super::{payments::Payments, *};
use crate::{digest, invalid};
use std::collections::BTreeMap;

fn parse_packs<'a>(rules: &'a str, plans: &str) -> Result<BTreeMap<&'a str, i64>> {
    let mut packs = BTreeMap::new();
    if rules.trim().is_empty() {
        return Ok(packs);
    }
    let prices = catalog(plans)?;
    let bad = || Error::Internal("Invalid ZIDREN_STRIPE_CREDITS.".into());
    for spec in rules.split(',').map(str::trim) {
        let (name, value) = spec.split_once('=').ok_or_else(bad)?;
        let units = value.parse::<i64>().map_err(|_| bad())?;
        if !(1..=1_000_000_000).contains(&units)
            || !matches!(prices.get(name), Some((StripeMode::Payment, _)))
            || packs.insert(name, units).is_some()
        {
            return Err(bad());
        }
    }
    Ok(packs)
}

pub(super) fn pack_size(plans: &str, name: &str) -> Result<Option<i64>> {
    let rules = match std::env::var("ZIDREN_STRIPE_CREDITS") {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Err(_) => return Err(Error::Internal("Invalid ZIDREN_STRIPE_CREDITS.".into())),
    };
    Ok(parse_packs(&rules, plans)?.get(name).copied())
}

impl Stripe<'_> {
    pub(super) fn credit_checkout(
        &self,
        price: &str,
        credits: i64,
        success: &str,
        back: &str,
    ) -> Result<CheckoutSession> {
        valid_url(success)?;
        valid_url(back)?;
        let customer = self.customer()?;
        let mode = live(&key()?);
        #[derive(Deserialize)]
        struct Created {
            #[serde(flatten)]
            session: CheckoutSession,
            amount_total: i64,
            currency: String,
            customer: String,
            mode: String,
            livemode: bool,
        }
        let created: Created =
            self.checkout_request(price, StripeMode::Payment, 1, success, back, &customer)?;
        let session = created.session;
        valid_id(&session.id, "cs")?;
        valid_url(&session.url)?;
        if created.customer != customer
            || created.livemode != mode
            || created.mode != "payment"
            || created.amount_total <= 0
            || created.currency.len() != 3
            || !created.currency.bytes().all(|c| c.is_ascii_lowercase())
        {
            return Err(Error::Internal("Invalid credit checkout.".into()));
        }
        let db = self.ctx.identity();
        let args = (
            &session.id,
            i64::from(mode),
            &customer,
            price,
            created.amount_total,
            &created.currency,
            credits,
        );
        let inserted = db.execute(
            "INSERT OR IGNORE INTO zidren_credit_orders(session_id,live,customer_id,price_id,amount,currency,credits)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",args)?;
        if inserted == 0 && !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_credit_orders WHERE session_id=?1 AND live=?2 AND customer_id=?3
             AND price_id=?4 AND amount=?5 AND currency=?6 AND credits=?7)",args,|r|r.get::<_,bool>(0))? {
            return Err(Error::Internal("Conflicting credit checkout.".into()));
        }
        Ok(session)
    }
}

struct Order {
    customer: String,
    price: String,
    amount: i64,
    currency: String,
    credits: i64,
}

impl Order {
    fn verify(&self, session: &Data, id: &str, mode: bool, intent: &str) -> Result<()> {
        let lines = &session["line_items"];
        let item = &lines["data"][0];
        if session["id"] != id
            || session["livemode"] != mode
            || session["customer"] != self.customer
            || session["mode"] != "payment"
            || session["status"] != "complete"
            || session["payment_status"] != "paid"
            || session["payment_intent"] != intent
            || session["currency"] != self.currency
            || session["amount_total"] != self.amount
            || lines["has_more"] != false
            || lines["data"].as_array().is_none_or(|v| v.len() != 1)
            || item["quantity"] != 1
            || item["price"]["id"] != self.price
            || item["amount_total"] != self.amount
            || item["currency"] != self.currency
        {
            return Err(Error::Internal(
                "Credit checkout verification failed.".into(),
            ));
        }
        Ok(())
    }

    fn settle(&self, ctx: &Context, id: &str, mode: i64, intent: &str) -> Result<()> {
        let tx = ctx.identity().transaction()?;
        // A second event ID or concurrent retry must not mint another pack.
        let first = tx.execute(
            "UPDATE zidren_credit_orders SET intent_id=?3 WHERE session_id=?1 AND live=?2 AND intent_id IS NULL",
            (id,mode,intent))? == 1;
        if first
            && !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_credit_refunds WHERE intent_id=?1 AND live=?2)",
                (intent, mode),
                |r| r.get::<_, bool>(0),
            )?
        {
            tx.execute("INSERT OR IGNORE INTO zidren_credit_balances(customer_id,live,balance) VALUES(?1,?2,0)",
                (&self.customer,mode))?;
            if tx.execute(
                "UPDATE zidren_credit_balances SET balance=balance+?3 WHERE customer_id=?1 AND live=?2 AND balance<=?4",
                (&self.customer,mode,self.credits,i64::MAX-self.credits))? != 1 {
                return Err(Error::Internal("Credit balance overflow.".into()));
            }
        }
        tx.commit()?;
        Ok(())
    }
}

impl StripeEvent {
    pub(super) fn reconcile_credits(&self, ctx: &Context) -> Result<()> {
        let object = &self.data.object;
        let mode = i64::from(self.livemode);
        if self.event_type == "charge.refunded" && object["refunded"] == true {
            if let Some(intent) = object["payment_intent"].as_str()
                && let Some(customer) = object["customer"].as_str()
                && ctx.identity().query_row(
                    "SELECT EXISTS(SELECT 1 FROM zidren_credit_orders
                    WHERE customer_id=?1 AND live=?2 AND (intent_id IS NULL OR intent_id=?3))",
                    (customer, mode, intent),
                    |r| r.get::<_, bool>(0),
                )?
            {
                valid_id(intent, "pi")?;
                refund(ctx, customer, intent, mode)?;
            }
            return Ok(());
        }
        if !matches!(
            self.event_type.as_str(),
            "checkout.session.completed" | "checkout.session.async_payment_succeeded"
        ) || object["mode"] != "payment"
            || object["payment_status"] != "paid"
        {
            return Ok(());
        }
        let Some(id) = object["id"].as_str() else {
            return Ok(());
        };
        let order = ctx
            .identity()
            .query_row(
                "SELECT customer_id,price_id,amount,currency,credits FROM zidren_credit_orders
             WHERE session_id=?1 AND live=?2 AND intent_id IS NULL",
                (id, mode),
                |row| {
                    Ok(Order {
                        customer: row.get(0)?,
                        price: row.get(1)?,
                        amount: row.get(2)?,
                        currency: row.get(3)?,
                        credits: row.get(4)?,
                    })
                },
            )
            .optional()?;
        let Some(order) = order else {
            return Ok(());
        };
        valid_id(id, "cs")?;
        let intent = object["payment_intent"].as_str().ok_or(Error::Forbidden)?;
        valid_id(intent, "pi")?;
        if object["customer"] != order.customer
            || object["amount_total"] != order.amount
            || object["currency"] != order.currency
        {
            return Err(Error::Forbidden);
        }
        let session: Data = ctx.stripe().call(
            reqwest::Method::GET,
            &format!("/v1/checkout/sessions/{id}"),
            &[("expand[]", "line_items")],
            None,
        )?;
        order.verify(&session, id, self.livemode, intent)?;
        order.settle(ctx, id, mode, intent)
    }
}

fn refund(ctx: &Context, customer: &str, intent: &str, mode: i64) -> Result<()> {
    let tx = ctx.identity().transaction()?;
    // Record a full refund even if Stripe delivers it before payment confirmation.
    let first = tx.execute(
        "INSERT OR IGNORE INTO zidren_credit_refunds(intent_id,live) VALUES(?1,?2)",
        (intent, mode),
    )? == 1;
    if first {
        let credits: Option<i64> = tx.query_row(
            "SELECT credits FROM zidren_credit_orders WHERE intent_id=?1 AND live=?2 AND customer_id=?3",
            (intent, mode, customer), |r| r.get(0)).optional()?;
        if let Some(units) = credits {
            let changed = tx.execute(
                "UPDATE zidren_credit_balances SET balance=balance-?3 WHERE customer_id=?1 AND live=?2",
                (customer, mode, units))?;
            if changed != 1 {
                return Err(Error::Internal("Missing credit balance.".into()));
            }
        }
    }
    tx.commit()?;
    Ok(())
}

impl Payments<'_> {
    /// Number of credits offered by a configured one-time checkout.
    pub fn pack_credits(&self, alias: &str) -> Result<Option<i64>> {
        pack_size(
            &std::env::var("ZIDREN_STRIPE_PLANS").unwrap_or_default(),
            alias,
        )
    }

    /// Returns zero for visitors and accounts without purchases. Refunds may leave a debt.
    pub fn credits(&self) -> Result<i64> {
        if self.0.ctx.user.is_none()
            || self.0.ctx.is_guest()?
            || std::env::var_os("STRIPE_SECRET_KEY").is_none()
        {
            return Ok(0);
        }
        let Some(customer) = self.0.existing_customer(false)? else {
            return Ok(0);
        };
        let mode = i64::from(live(&key()?));
        Ok(self
            .0
            .ctx
            .identity()
            .query_row(
                "SELECT balance FROM zidren_credit_balances WHERE customer_id=?1 AND live=?2",
                (customer, mode),
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0))
    }

    /// True for a new debit, false for a retry with the same operation ID and cost.
    pub fn spend_credits(&self, units: u32, operation: &str) -> Result<bool> {
        if units == 0 || operation.trim().is_empty() || operation.len() > 255 {
            return Err(invalid("Invalid credit operation."));
        }
        let units = i64::from(units);
        let tx = self.0.ctx.identity().transaction()?;
        let customer = self.0.existing_customer(false)?.ok_or(Error::Forbidden)?;
        let mode = i64::from(live(&key()?));
        let id = digest(operation);
        let fresh = tx.execute(
            "INSERT OR IGNORE INTO zidren_credit_debits(customer_id,live,operation_id,credits,created)
             VALUES(?1,?2,?3,?4,unixepoch())", (&customer,mode,&id,units))?==1;
        if fresh {
            if tx.execute(
                "UPDATE zidren_credit_balances SET balance=balance-?3 WHERE customer_id=?1 AND live=?2 AND balance>=?3",
                (&customer,mode,units))? != 1 {
                return Err(invalid("Insufficient credits."));
            }
        } else {
            let previous: i64 = tx.query_row(
                "SELECT credits FROM zidren_credit_debits WHERE customer_id=?1 AND live=?2 AND operation_id=?3",
                (&customer,mode,id),|r|r.get(0))?;
            if previous != units {
                return Err(invalid("Credit operation has a different cost."));
            }
        }
        tx.commit()?;
        Ok(fresh)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_known_one_time_prices_can_issue_packs() {
        let plans = "pack:payment:price_P,pro:subscription:price_A";
        assert_eq!(parse_packs("pack=100", plans).unwrap()["pack"], 100);
        for bad in [
            "missing=1",
            "pro=2",
            "pack=-1",
            "pack=0",
            "pack=1000000001",
            "pack=1,pack=2",
        ] {
            assert!(parse_packs(bad, plans).is_err());
        }
    }

    #[test]
    fn require_one_exact_paid_line() {
        let order = Order {
            customer: "cus_A".into(),
            price: "price_P".into(),
            amount: 200,
            currency: "ron".into(),
            credits: 5,
        };
        let session = crate::json!({"id":"cs_A","customer":"cus_A","mode":"payment","livemode":false,
            "status":"complete","payment_status":"paid","payment_intent":"pi_A","currency":"ron","amount_total":200,
            "line_items":{"has_more":false,"data":[{"price":{"id":"price_P"},"quantity":1,"currency":"ron","amount_total":200}]}});
        let verify = |data: &Data| order.verify(data, "cs_A", false, "pi_A");
        verify(&session).unwrap();
        for field in [
            "id",
            "customer",
            "livemode",
            "mode",
            "status",
            "payment_status",
            "payment_intent",
            "currency",
            "amount_total",
            "line_items",
        ] {
            let mut bad = session.clone();
            bad[field] = Data::Null;
            assert!(verify(&bad).is_err());
        }
        let mut bad = session.clone();
        bad["line_items"]["has_more"] = true.into();
        assert!(verify(&bad).is_err());
        for field in ["quantity", "price", "currency", "amount_total"] {
            let mut bad = session.clone();
            bad["line_items"]["data"][0][field] = Data::Null;
            assert!(verify(&bad).is_err());
        }
    }
}
