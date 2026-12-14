//! Account-scoped plan checks. Stripe IDs and credentials stay on the server.
use super::*;
use crate::{auth::random_token, invalid};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, Weak};

// Serialize refreshes for one customer without holding a database transaction
// over HTTP. Revisions still protect against writers in other server processes.
fn customer_lock(customer: &str) -> Arc<Mutex<()>> {
    static LOCKS: Mutex<BTreeMap<String, Weak<Mutex<()>>>> = Mutex::new(BTreeMap::new());
    let mut locks = LOCKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(lock) = locks.get(customer).and_then(Weak::upgrade) {
        return lock;
    }
    locks.retain(|_, entry| entry.strong_count() != 0);
    let lock = Arc::new(Mutex::new(()));
    locks.insert(customer.to_owned(), Arc::downgrade(&lock));
    lock
}

pub struct Payments<'a>(pub(super) Stripe<'a>);

impl Context {
    pub fn payments(&self) -> Payments<'_> {
        Payments(self.stripe())
    }
}

impl Stripe<'_> {
    pub(super) fn sync_customer(&self, customer: &str) -> Result<Vec<Subscription>> {
        self.read_subscriptions(customer, false)
    }

    fn read_subscriptions(&self, customer: &str, allow_cached: bool) -> Result<Vec<Subscription>> {
        let mode = i64::from(live(&key()?));
        let lock = customer_lock(customer);
        let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
        let db = self.ctx.identity();
        // Another request may have populated the cache while we waited.
        if allow_cached
            && let Some(payload) = db
                .query_row(
                    "SELECT payload FROM zidren_stripe_snapshots
             WHERE customer_id=?1 AND live=?2 AND synced>unixepoch()-3600",
                    (customer, mode),
                    |r| r.get::<_, String>(0),
                )
                .optional()?
        {
            return serde_json::from_str(&payload)
                .map_err(|_| Error::Internal("Corrupt subscription snapshot.".into()));
        }
        // Stamp the request before HTTP. A slower response cannot overwrite a newer sync.
        let revision = random_token();
        db.execute(
            "INSERT OR IGNORE INTO zidren_stripe_snapshots(customer_id,live,revision,payload,synced)
             VALUES(?1,?2,?3,'[]',0)",(customer,mode,&revision))?;
        db.execute(
            "UPDATE zidren_stripe_snapshots SET revision=?3,synced=0 WHERE customer_id=?1 AND live=?2",
            (customer, mode, &revision),
        )?;
        let subscriptions = self.fetch_subscriptions(customer)?;
        let payload =
            serde_json::to_string(&subscriptions).map_err(|e| Error::Internal(e.to_string()))?;
        if db.execute(
            "UPDATE zidren_stripe_snapshots SET payload=?4,synced=unixepoch()
             WHERE customer_id=?1 AND live=?2 AND revision=?3",
            (customer, mode, &revision, payload),
        )? == 0
        {
            // MySQL reports zero for an unchanged row within the same second.
            let latest: String = db.query_row(
                "SELECT revision FROM zidren_stripe_snapshots WHERE customer_id=?1 AND live=?2",
                (customer, mode),
                |r| r.get(0),
            )?;
            if latest != revision {
                return Err(Error::Internal("Stripe sync superseded. Retry.".into()));
            }
        }
        Ok(subscriptions)
    }
}

impl StripeEvent {
    pub fn organization_id(&self, ctx: &Context) -> Result<Option<String>> {
        let Some(customer) = self.data.object["customer"].as_str() else {
            return Ok(None);
        };
        valid_id(customer, "cus")?;
        Ok(ctx.identity().query_row(
            "SELECT organization_id FROM zidren_stripe_organizations WHERE customer_id=?1 AND live=?2",
            (customer,i64::from(self.livemode)),|row| row.get(0)).optional()?)
    }

    pub(super) fn reconcile(&self, ctx: &Context) -> Result<()> {
        self.reconcile_credits(ctx)?;
        if self.event_type == "customer.deleted" {
            if let Some(customer) = self.data.object["id"].as_str() {
                valid_id(customer, "cus")?;
                let mode = i64::from(self.livemode);
                let db = ctx.identity();
                let tx = db.unchecked_transaction()?;
                tx.execute(
                    "DELETE FROM zidren_stripe_customers WHERE customer_id=?1 AND live=?2",
                    (customer, mode),
                )?;
                tx.execute(
                    "DELETE FROM zidren_stripe_organizations WHERE customer_id=?1 AND live=?2",
                    (customer, mode),
                )?;
                tx.execute(
                    "DELETE FROM zidren_stripe_snapshots WHERE customer_id=?1 AND live=?2",
                    (customer, mode),
                )?;
                tx.commit()?;
            }
            return Ok(());
        }
        let refresh = self.event_type.starts_with("customer.subscription.")
            || (self.event_type == "checkout.session.completed"
                && self.data.object["mode"] == "subscription")
            || matches!(
                self.event_type.as_str(),
                "invoice.paid" | "invoice.payment_failed"
            );
        if refresh
            && let Some(customer) = self.data.object["customer"].as_str()
            && (self.user_id(ctx)?.is_some() || self.organization_id(ctx)?.is_some())
        {
            // A signed event can be old. Use the current state from Stripe instead.
            ctx.stripe().sync_customer(customer)?;
        }
        Ok(())
    }
}

pub(super) fn trial_days(settings: &str, plans: &str, name: &str) -> Result<Option<u16>> {
    if settings.trim().is_empty() {
        return Ok(None);
    }
    let prices = catalog(plans)?;
    let bad = || Error::Internal("Invalid ZIDREN_STRIPE_TRIALS.".into());
    let mut trials = BTreeMap::new();
    for rule in settings.split(',').map(str::trim) {
        let (alias, value) = rule.split_once('=').ok_or_else(bad)?;
        let days = value.parse::<u16>().map_err(|_| bad())?;
        if !(1..=730).contains(&days)
            || !matches!(prices.get(alias), Some((StripeMode::Subscription, _)))
            || trials.insert(alias, days).is_some()
        {
            return Err(bad());
        }
    }
    Ok(trials.get(name).copied())
}

impl Stripe<'_> {
    // All tabs share one pending trial per customer. Never replace the attempt
    // while Stripe can still accept the original session.
    pub(super) fn trial_checkout(
        &self,
        price: &str,
        days: u16,
        success: &str,
        back: &str,
        checked_at: i64,
    ) -> Result<CheckoutSession> {
        valid_url(success)?;
        valid_url(back)?;
        let customer = self.customer()?;
        let mode = i64::from(live(&key()?));
        let db = self.ctx.identity();
        let prefix = match &self.discount {
            None => format!("{price}:{days}:"),
            Some(discount) => {
                let (field, value) = discount.field();
                format!(
                    "discount:{}:",
                    crate::digest(&format!("{price}:{days}:{field}:{value}"))
                )
            }
        };
        let attempt = format!("{prefix}{}", random_token());
        db.execute(
            "DELETE FROM zidren_stripe_trials WHERE customer_id=?1 AND live=?2 AND created<?3",
            (&customer, mode, checked_at - 3900),
        )?;
        db.execute(
            "INSERT OR IGNORE INTO zidren_stripe_trials(customer_id,live,attempt,created)
             VALUES(?1,?2,?3,?4)",
            (&customer, mode, attempt, now()?),
        )?;
        let (attempt, created): (String, i64) = db.query_row(
            "SELECT attempt,created FROM zidren_stripe_trials WHERE customer_id=?1 AND live=?2",
            (&customer, mode),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        if !attempt.starts_with(&prefix) || created + 3600 <= now()? {
            return Err(invalid(
                "A trial checkout is pending. Finish it or try again after it expires.",
            ));
        }
        let session: CheckoutSession = self.checkout_call(
            &[
                ("mode", "subscription"),
                ("customer", &customer),
                ("line_items[0][price]", price),
                ("line_items[0][quantity]", "1"),
                ("subscription_data[trial_period_days]", &days.to_string()),
                ("expires_at", &(created + 3600).to_string()),
                ("success_url", success),
                ("cancel_url", back),
            ],
            Some(&attempt),
        )?;
        valid_url(&session.url)?;
        Ok(session)
    }
}

pub(super) fn now() -> Result<i64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Error::Internal("Invalid system clock.".into()))?
        .as_secs() as i64)
}

fn granted(plans: &str, subscriptions: &[Subscription], time: i64) -> Result<Vec<String>> {
    let catalog = catalog(plans)?;
    let mut aliases = BTreeSet::new();
    for sub in subscriptions {
        if !matches!(sub.status.as_str(), "active" | "trialing")
            || sub.cancel_at.is_some_and(|t| t <= time)
            || (sub.status == "trialing" && sub.trial_end.is_none_or(|t| t <= time))
        {
            continue;
        }
        for item in &sub.items.data {
            if item.quantity == Some(0)
                || item
                    .current_period_end
                    .or(sub.current_period_end)
                    .is_none_or(|t| t <= time)
            {
                continue;
            }
            for (name, (mode, price)) in &catalog {
                if matches!(mode, StripeMode::Subscription) && item.price.id == *price {
                    aliases.insert(name.to_string());
                }
            }
        }
    }
    Ok(aliases.into_iter().collect())
}

fn quota(settings: &str, plans: &[String], resource: &str) -> Result<Option<u64>> {
    let bad = || Error::Internal("Invalid ZIDREN_PLAN_LIMITS.".into());
    let mut limits = BTreeMap::new();
    if settings.trim().is_empty() {
        return Ok(None);
    }
    for rule in settings.split(',').map(str::trim) {
        let Some((key, value)) = rule.split_once('=') else {
            return Err(bad());
        };
        let Some((alias, feature)) = key.split_once('.') else {
            return Err(bad());
        };
        if [alias, feature].iter().any(|name| {
            name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        }) {
            return Err(bad());
        }
        let count = value.parse::<u64>().map_err(|_| bad())?;
        if limits.insert((alias, feature), count).is_some() {
            return Err(bad());
        }
    }
    Ok(plans
        .iter()
        .filter_map(|name| limits.get(&(name.as_str(), resource)).copied())
        .max())
}

impl Payments<'_> {
    /// Members may consume a plan. Only owners can change billing through Stripe.
    pub fn organization(mut self, id: &str) -> Result<Self> {
        self.0.organization = Some(id.to_owned());
        self.0.authorize(false)?;
        Ok(self)
    }

    pub fn plans(&self) -> Result<Vec<String>> {
        if self.0.ctx.user.is_none()
            || self.0.ctx.is_guest()?
            || std::env::var_os("STRIPE_SECRET_KEY").is_none()
        {
            return Ok(vec![]);
        }
        let Some(customer) = self.0.existing_customer(false)? else {
            return Ok(vec![]);
        };
        let subscriptions = self.0.read_subscriptions(&customer, true)?;
        granted(&configured("ZIDREN_STRIPE_PLANS")?, &subscriptions, now()?)
    }

    pub fn has_plan(&self, name: &str) -> Result<bool> {
        Ok(self.plans()?.iter().any(|p| p == name))
    }

    pub fn require_plan(&self, name: &str) -> Result<()> {
        if self.has_plan(name)? {
            Ok(())
        } else {
            Err(Error::Forbidden)
        }
    }

    pub fn limit(&self, resource: &str) -> Result<Option<u64>> {
        quota(
            &std::env::var("ZIDREN_PLAN_LIMITS").unwrap_or_default(),
            &self.plans()?,
            resource,
        )
    }

    /// Check the current usage before adding one unit. This does not reserve a slot.
    pub fn check_limit(&self, resource: &str, used: u64) -> Result<()> {
        match self.limit(resource)? {
            Some(max) if used < max => Ok(()),
            Some(_) => Err(invalid("Plan limit reached.")),
            None => Err(Error::Forbidden),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_current_recurring_items_grant_access() {
        let mut sub:Subscription=serde_json::from_value(crate::json!({
            "id":"sub_demo","customer":"cus_test","status":"trialing","trial_end":50,
            "cancel_at_period_end":true,"items":{"data":[{"price":{"id":"price_A"},"current_period_end":100}]}
        })).unwrap();
        let plans = "pro:subscription:price_A,pack:payment:price_A";
        let access = |s: &Subscription, t| granted(plans, std::slice::from_ref(s), t).unwrap();
        assert_eq!(access(&sub, 49), ["pro"]);
        assert!(access(&sub, 50).is_empty());
        sub.status = "active".into();
        assert_eq!(access(&sub, 50), ["pro"]);
        assert!(access(&sub, 100).is_empty());
        sub.cancel_at = Some(80);
        assert!(access(&sub, 80).is_empty());
        sub.cancel_at = None;
        sub.items.data[0].current_period_end = None;
        assert!(access(&sub, 10).is_empty());
        sub.current_period_end = Some(90);
        assert_eq!(access(&sub, 10), ["pro"]);
        for status in ["canceled", "incomplete", "unpaid", "paused", "past_due"] {
            sub.status = status.into();
            assert!(access(&sub, 10).is_empty());
        }
    }

    #[tokio::test]
    async fn billing_scope_checks_membership_and_session_each_time() {
        use crate::{Orm, Params, Query, db, mail::Mailer};
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let mut ctx = Context::start(
            db::open(file.path()).unwrap(),
            Orm::test_pool(),
            Params::new(),
            Query::default(),
            None,
            Mailer::Off,
            Arc::from([]),
        )
        .unwrap();
        assert!(ctx.payments().require_plan("pro").is_err());
        ctx.register("owner@example.invalid", "original passphrase")
            .unwrap();
        let id = ctx.require_user().unwrap().id;
        let org = ctx.auth_mut().create_organization("North").unwrap();
        assert!(ctx.payments().organization("different").is_err());
        let manager = ctx.stripe().organization(&org).unwrap();
        let member = ctx.payments().organization(&org).unwrap();
        ctx.db
            .execute(
                "UPDATE zidren_memberships SET role='member' WHERE user_id=?1",
                [id],
            )
            .unwrap();
        assert!(manager.authorize(true).is_err());
        assert_eq!(member.0.authorize(false).unwrap(), id);
        ctx.db
            .execute("DELETE FROM zidren_memberships WHERE user_id=?1", [id])
            .unwrap();
        assert!(member.0.authorize(false).is_err());
        assert_eq!(ctx.stripe().authorize(true).unwrap(), id);
        ctx.db
            .execute("DELETE FROM zidren_sessions WHERE user_id=?1", [id])
            .unwrap();
        assert!(ctx.stripe().authorize(true).is_err());
    }

    #[test]
    fn trial_settings_only_accept_known_recurring_plans() {
        let catalog = "pro:subscription:price_P,pack:payment:price_X";
        assert_eq!(trial_days("pro=14", catalog, "pro").unwrap(), Some(14));
        assert_eq!(trial_days("pro=14", catalog, "pack").unwrap(), None);
        for bad in [
            "pro=0",
            "pro=731",
            "none=2",
            "pack=7",
            "pro=1,pro=2",
            "pro=-5",
        ] {
            assert!(trial_days(bad, catalog, "pro").is_err());
        }
    }

    #[test]
    fn quotas_never_grant_unknown_resources() {
        let settings = "basic.projects=1,pro.projects=10,pro.users=0";
        let plans = ["basic".into(), "pro".into()];
        assert_eq!(quota(settings, &plans, "projects").unwrap(), Some(10));
        assert_eq!(quota(settings, &plans, "users").unwrap(), Some(0));
        assert_eq!(quota(settings, &plans, "other").unwrap(), None);
        assert_eq!(quota(settings, &[], "projects").unwrap(), None);
        assert!(quota("pro.x=1,pro.x=3", &plans, "x").is_err());
    }
}
