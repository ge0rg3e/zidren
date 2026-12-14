//! Merchant-only operations. Customer billing roles never imply merchant access.
use super::*;
use crate::{digest, invalid};
use reqwest::Method;

pub struct Merchant<'a> {
    stripe: Stripe<'a>,
    customer: String,
    live: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Refund {
    pub id: String,
    pub payment_intent: String,
    pub amount: i64,
    pub currency: String,
    pub status: Option<String>,
    #[serde(skip_serializing)]
    charge: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Dispute {
    pub id: String,
    pub payment_intent: Option<String>,
    pub amount: i64,
    pub currency: String,
    pub reason: String,
    pub status: String,
    pub evidence_details: DisputeEvidence,
    #[serde(skip_serializing)]
    charge: String,
    #[serde(skip_serializing)]
    livemode: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DisputeEvidence {
    pub due_by: Option<i64>,
    pub has_evidence: bool,
    pub past_due: bool,
    pub submission_count: u64,
}

#[derive(Deserialize)]
struct Charge {
    id: String,
    customer: Option<String>,
    livemode: bool,
    payment_intent: Option<String>,
}

impl Stripe<'_> {
    fn charge(&self, id: &str, intent: Option<&str>, mode: bool) -> Result<Charge> {
        valid_id(id, "ch")?;
        let charge: Charge = self.call(Method::GET, &format!("/v1/charges/{id}"), &[], None)?;
        if charge.id != id || charge.livemode != mode || charge.payment_intent.as_deref() != intent
        {
            return Err(Error::Forbidden);
        }
        if let Some(customer) = &charge.customer {
            valid_id(customer, "cus")?;
        }
        Ok(charge)
    }

    fn operator(&self) -> Result<i64> {
        if self.organization.is_some() {
            return Err(Error::Forbidden);
        }
        let id = self.authorize(true)?;
        let expected = format!("{id}:{}", self.ctx.require_user()?.email);
        if !self.ctx.email_verified()?
            || !std::env::var("ZIDREN_STRIPE_OPERATORS")
                .unwrap_or_default()
                .split(',')
                .any(|entry| entry.trim() == expected)
        {
            return Err(Error::Forbidden);
        }
        Ok(id)
    }
}

impl<'a> Stripe<'a> {
    /// Select a personal customer for merchant operations. Requires a verified operator session.
    pub fn merchant_user(&self, user: i64) -> Result<Merchant<'a>> {
        self.operator()?;
        let live = live(&key()?);
        let customer = self.ctx.identity().query_row(
            "SELECT customer_id FROM zidren_stripe_customers WHERE user_id=?1 AND live=?2 AND customer_id IS NOT NULL",
            (user,i64::from(live)), |r|r.get(0)).optional()?.ok_or(Error::Forbidden)?;
        Ok(Merchant {
            stripe: self.clone(),
            customer,
            live,
        })
    }

    /// The target is the organization being billed, independent of the operator's active organization.
    pub fn merchant_organization(&self, id: &str) -> Result<Merchant<'a>> {
        self.operator()?;
        let live = live(&key()?);
        let customer = self.ctx.identity().query_row(
            "SELECT customer_id FROM zidren_stripe_organizations WHERE organization_id=?1 AND live=?2 AND customer_id IS NOT NULL",
            (id,i64::from(live)), |r|r.get(0)).optional()?.ok_or(Error::Forbidden)?;
        Ok(Merchant {
            stripe: self.clone(),
            customer,
            live,
        })
    }
}

// One business operation across all operators. Never repeat an ambiguous POST
// after Stripe's idempotency window, even following a crash or network timeout.
struct Operation {
    key: String,
    mode: i64,
    result: Option<String>,
}

impl Operation {
    fn begin(
        merchant: &Merchant<'_>,
        operation: &str,
        path: &str,
        fields: &[(&str, &str)],
    ) -> Result<Self> {
        if operation.trim().is_empty() || operation.len() > 255 {
            return Err(invalid("Supply a unique merchant operation ID."));
        }
        let operator = merchant.stripe.operator()?;
        let mode = i64::from(merchant.live);
        let key = digest(&format!("merchant:{mode}:{operation}"));
        let fingerprint = digest(
            &serde_json::to_string(&(&merchant.customer, path, fields))
                .map_err(|_| Error::Internal("Invalid Stripe operation.".into()))?,
        );
        Self::reserve(merchant.stripe.ctx, key, mode, &fingerprint, operator)
    }

    fn reserve(
        ctx: &Context,
        key: String,
        mode: i64,
        fingerprint: &str,
        operator: i64,
    ) -> Result<Self> {
        let db = ctx.identity();
        db.execute(
            "INSERT OR IGNORE INTO zidren_stripe_operations(operation_id,live,fingerprint,operator_id,created)
             VALUES(?1,?2,?3,?4,unixepoch())",
            (&key, mode, fingerprint, operator),
        )?;
        let (stored, result, age): (String, Option<String>, i64) = db.query_row(
            "SELECT fingerprint,result_id,unixepoch()-created FROM zidren_stripe_operations
             WHERE operation_id=?1 AND live=?2",
            (&key, mode),
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        if stored != fingerprint {
            return Err(invalid(
                "This merchant operation ID has different parameters.",
            ));
        }
        if result.is_none() && !(0..23 * 3600).contains(&age) {
            return Err(invalid(
                "Check the original operation in Stripe before continuing.",
            ));
        }
        Ok(Self { key, mode, result })
    }

    fn complete(self, ctx: &Context, id: &str) -> Result<()> {
        let db = ctx.identity();
        db.execute(
            "UPDATE zidren_stripe_operations SET result_id=?3
             WHERE operation_id=?1 AND live=?2 AND result_id IS NULL",
            (&self.key, self.mode, id),
        )?;
        let stored: String = db.query_row(
            "SELECT result_id FROM zidren_stripe_operations WHERE operation_id=?1 AND live=?2",
            (&self.key, self.mode),
            |r| r.get(0),
        )?;
        if stored != id {
            return Err(Error::Internal(
                "Conflicting Stripe operation result.".into(),
            ));
        }
        Ok(())
    }
}

impl Merchant<'_> {
    fn owned_charge(&self, id: &str, intent: Option<&str>) -> Result<()> {
        if self.stripe.charge(id, intent, self.live)?.customer.as_ref() != Some(&self.customer) {
            return Err(Error::Forbidden);
        }
        Ok(())
    }

    /// Refund the remaining amount (None) or a specific amount in minor currency units.
    pub fn refund(&self, intent: &str, amount: Option<i64>, operation: &str) -> Result<Refund> {
        valid_id(intent, "pi")?;
        if amount.is_some_and(|n| n <= 0) {
            return Err(invalid("Refund amount must be positive."));
        }
        let path = "/v1/refunds";
        let value = amount.map(|n| n.to_string());
        let mut fields = vec![("payment_intent", intent)];
        if let Some(value) = value.as_deref() {
            fields.push(("amount", value));
        }
        let op = Operation::begin(self, operation, path, &fields)?;
        if let Some(id) = op.result {
            return self.get_refund(&id);
        }
        let payment: Data = self.stripe.call(
            Method::GET,
            &format!("/v1/payment_intents/{intent}"),
            &[("expand[]", "latest_charge")],
            None,
        )?;
        let charge = &payment["latest_charge"];
        let charge_id = charge["id"].as_str().ok_or(Error::Forbidden)?;
        valid_id(charge_id, "ch")?;
        if payment["id"] != intent
            || payment["customer"] != self.customer
            || payment["livemode"] != self.live
            || charge["customer"] != self.customer
            || charge["livemode"] != self.live
            || charge["payment_intent"] != intent
            || payment["currency"] != charge["currency"]
        {
            return Err(Error::Forbidden);
        }
        if payment["currency"]
            .as_str()
            .is_none_or(|v| v.len() != 3 || !v.bytes().all(|c| c.is_ascii_lowercase()))
        {
            return Err(Error::Forbidden);
        }
        let captured = charge["amount_captured"].as_i64().ok_or(Error::Forbidden)?;
        let refunded = charge["amount_refunded"].as_i64().ok_or(Error::Forbidden)?;
        if payment["status"] != "succeeded"
            || charge["paid"] != true
            || charge["disputed"] != false
            || refunded < 0
            || captured <= refunded
            || amount.is_some_and(|n| n > captured - refunded)
        {
            return Err(invalid(
                "Check the refundable balance and payment status in Stripe.",
            ));
        }
        let result: Refund = self
            .stripe
            .request(Method::POST, path, &fields, Some(&op.key))?;
        valid_id(&result.id, "re")?;
        if result.payment_intent != intent
            || result.charge != charge_id
            || charge["currency"] != result.currency
            || result.amount <= 0
            || result.amount > captured
            || amount.is_some_and(|n| n != result.amount)
        {
            return Err(Error::Forbidden);
        }
        op.complete(self.stripe.ctx, &result.id)?;
        Ok(result)
    }

    pub fn get_refund(&self, id: &str) -> Result<Refund> {
        self.stripe.operator()?;
        valid_id(id, "re")?;
        let refund: Refund =
            self.stripe
                .call(Method::GET, &format!("/v1/refunds/{id}"), &[], None)?;
        if refund.id != id {
            return Err(Error::Forbidden);
        }
        self.owned_charge(&refund.charge, Some(&refund.payment_intent))?;
        Ok(refund)
    }

    pub fn dispute(&self, id: &str) -> Result<Dispute> {
        self.stripe.operator()?;
        valid_id(id, "du")?;
        let dispute: Dispute =
            self.stripe
                .call(Method::GET, &format!("/v1/disputes/{id}"), &[], None)?;
        if dispute.id != id || dispute.livemode != self.live {
            return Err(Error::Forbidden);
        }
        self.owned_charge(&dispute.charge, dispute.payment_intent.as_deref())?;
        Ok(dispute)
    }

    /// Save text evidence for review without sending anything to the bank.
    pub fn stage_evidence(&self, id: &str, text: &str, operation: &str) -> Result<Dispute> {
        if text.trim().is_empty() || text.len() > 20_000 || text.contains('\0') {
            return Err(invalid("Provide up to 20000 bytes of text evidence."));
        }
        self.update_dispute(id, operation, DisputeAction::Stage(text))
    }

    /// Submit the evidence already staged on Stripe to the bank.
    pub fn submit_evidence(&self, id: &str, operation: &str) -> Result<Dispute> {
        self.update_dispute(id, operation, DisputeAction::Submit)
    }

    /// Irreversibly accept the dispute as lost.
    pub fn accept_dispute(&self, id: &str, operation: &str) -> Result<Dispute> {
        self.update_dispute(id, operation, DisputeAction::Accept)
    }

    fn update_dispute(
        &self,
        id: &str,
        operation: &str,
        action: DisputeAction<'_>,
    ) -> Result<Dispute> {
        valid_id(id, "du")?;
        let mut path = format!("/v1/disputes/{id}");
        let fields = match action {
            DisputeAction::Stage(text) => {
                vec![("evidence[uncategorized_text]", text), ("submit", "false")]
            }
            DisputeAction::Submit => vec![("submit", "true")],
            DisputeAction::Accept => {
                path.push_str("/close");
                vec![]
            }
        };
        let op = Operation::begin(self, operation, &path, &fields)?;
        let current = self.dispute(id)?;
        if let Some(result) = op.result {
            if result != id {
                return Err(Error::Forbidden);
            }
            return Ok(current);
        }
        if current.evidence_details.past_due
            || current
                .evidence_details
                .due_by
                .is_some_and(|due| due <= payments::now().unwrap_or(i64::MAX))
            || !matches!(
                current.status.as_str(),
                "warning_needs_response" | "needs_response" | "appeal_needs_response"
            )
            || (matches!(action, DisputeAction::Submit) && !current.evidence_details.has_evidence)
            || (matches!(action, DisputeAction::Accept) && current.status != "needs_response")
        {
            return Err(invalid(
                "Check the dispute status, deadline and evidence before continuing.",
            ));
        }
        let updated: Dispute = self
            .stripe
            .request(Method::POST, &path, &fields, Some(&op.key))?;
        if updated.id != current.id
            || updated.charge != current.charge
            || updated.payment_intent != current.payment_intent
            || updated.livemode != self.live
        {
            return Err(Error::Forbidden);
        }
        op.complete(self.stripe.ctx, id)?;
        Ok(updated)
    }
}

enum DisputeAction<'a> {
    Stage(&'a str),
    Submit,
    Accept,
}

#[cfg(test)]
pub(crate) fn check_operation_storage(ctx: &Context, id: &str) {
    let reserve = |mode, data| Operation::reserve(ctx, id.into(), mode, data, 1);
    let first = reserve(0, "params").unwrap();
    assert!(first.result.is_none());
    assert!(reserve(0, "changed").is_err());
    first.complete(ctx, "re_ok").unwrap();
    assert_eq!(
        reserve(0, "params").unwrap().result.as_deref(),
        Some("re_ok")
    );
    assert!(
        reserve(0, "params")
            .unwrap()
            .complete(ctx, "re_other")
            .is_err()
    );
    assert!(reserve(1, "other").unwrap().result.is_none());
}

impl StripeEvent {
    /// Refund and dispute events usually refer to a charge instead of a customer.
    /// Resolve that reference from Stripe, never from application metadata.
    pub(super) fn billing_customer(&self, ctx: &Context) -> Result<Option<String>> {
        let obj = &self.data.object;
        if self.event_type.starts_with("charge.dispute.")
            || self.event_type.starts_with("refund.")
            || self.event_type == "charge.refund.updated"
        {
            let Some(id) = obj["charge"].as_str() else {
                return Ok(None);
            };
            let charge = ctx
                .stripe()
                .charge(id, obj["payment_intent"].as_str(), self.livemode)?;
            if obj["customer"]
                .as_str()
                .is_some_and(|id| Some(id) != charge.customer.as_deref())
            {
                return Err(Error::Forbidden);
            }
            return Ok(charge.customer);
        }
        Ok(obj["customer"].as_str().map(str::to_owned))
    }

    /// A signed event snapshot for routing notifications. Fetch the current
    /// dispute before acting, as webhook delivery can be out of order.
    pub fn dispute(&self) -> Result<Option<Dispute>> {
        if !self.event_type.starts_with("charge.dispute.") {
            return Ok(None);
        }
        let dispute: Dispute = serde_json::from_value(self.data.object.clone())
            .map_err(|_| invalid("Invalid dispute event."))?;
        valid_id(&dispute.id, "du")?;
        valid_id(&dispute.charge, "ch")?;
        if dispute.livemode != self.livemode {
            return Err(Error::Forbidden);
        }
        Ok(Some(dispute))
    }

    pub fn refund(&self) -> Result<Option<Refund>> {
        if !self.event_type.starts_with("refund.") && self.event_type != "charge.refund.updated" {
            return Ok(None);
        }
        // The merchant refund API is scoped to PaymentIntent-backed charges.
        if self.data.object["payment_intent"].is_null() || self.data.object["charge"].is_null() {
            return Ok(None);
        }
        let refund: Refund = serde_json::from_value(self.data.object.clone())
            .map_err(|_| invalid("Invalid refund event."))?;
        valid_id(&refund.id, "re")?;
        valid_id(&refund.charge, "ch")?;
        valid_id(&refund.payment_intent, "pi")?;
        Ok(Some(refund))
    }
}
