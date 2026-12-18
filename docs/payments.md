# Stripe payments

Use `stripe.checkout` and `stripe.portal` in a Zidren page or `ctx.stripe()` in Rust. Zidren bundles the client, creates a customer on first checkout or portal access and links it to the signed-in account. Guest sessions cannot use billing.

## Try the demo

Run `zidren dev` in `examples/billing` and register at [localhost:3016](http://127.0.0.1:3016/). In a Stripe sandbox create recurring Pro and Basic prices, a one-time credit pack and enable the customer portal.

```shellscript
stripe listen --forward-to localhost:3016/webhooks/stripe
```

Use the listener’s signing secret in the server environment and restart the app.

```sh
STRIPE_SECRET_KEY="sk_test_REPLACE_ME" \
STRIPE_WEBHOOK_SECRET="whsec_REPLACE_ME" \
ZIDREN_STRIPE_PLANS="pro:subscription:price_PRO,basic:subscription:price_BASIC,pack:payment:price_PACK" \
ZIDREN_STRIPE_TRIALS="pro=14" \
ZIDREN_STRIPE_CREDITS="pack=100" \
ZIDREN_PLAN_LIMITS="pro.projects=10" \
ZIDREN_STRIPE_RETURN_URL="http://localhost:3016/" \
zidren dev
```

Test `/api/pro` before and after checkout. Expect 403 without Pro and 422 at the project limit.

## Configure plans

Set `ZIDREN_STRIPE_PLANS` to comma-separated `alias:mode:price_id` entries. Use unique aliases with letters, digits, underscores or hyphens. Choose `payment` for one-time purchases or `subscription` for recurring prices. Forms sell one unit.

Set `ZIDREN_STRIPE_RETURN_URL` and optionally `ZIDREN_STRIPE_SUCCESS_URL`. Use absolute HTTPS URLs or HTTP on loopback. Keep Stripe accounts and modes separate. Run the application’s `migrate` command before serving billing requests.

## Checkout and portal

The server selects the customer from the session and prices from configuration. Built-in billing actions allow eight attempts per account per five minutes.

```zidren
{#if auth.signed_in}
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pro" />
    <button>Subscribe to Pro</button>
  </form>
  <form action={stripe.portal}>
    <button>Manage billing</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

Existing subscribers can manage plans in the portal. Concurrent Checkout sessions can race. Enforce strict purchase limits in your order workflow.

## Promotion codes and coupons

Configure one discount rule per plan. Unlisted plans have no discount. Duplicate rules and unknown aliases fail validation.

```sh
ZIDREN_STRIPE_DISCOUNTS="pro=codes,basic=coupon:launch-25,pack=promotion:promo_EXAMPLE"
```

| Rule | Checkout experience |
| --- | --- |
| `pro=codes` | Customers enter a public code on Stripe's hosted page |
| `basic=coupon:launch-25` | Stripe applies the specified coupon ID automatically |
| `pack=promotion:promo_EXAMPLE` | Stripe applies a specific promotion code by its internal ID |

Restrict eligibility, dates and redemption limits in Stripe. Keep private offers off public aliases. Resolve pending trials before changing discounts.

## List and manage subscriptions

Read `stripe.subscriptions` on the billing page or call `ctx.stripe().subscriptions()?` after authentication. Guests and accounts without a customer see an empty list.

```zidren
{#each stripe.subscriptions as sub (sub.id)}
  <p>{sub.status}</p>
  {#if sub.status == "active" || sub.status == "trialing"}
    {#if sub.cancel_at_period_end}
      <form action={stripe.restore}>
        <input type="hidden" name="subscription" value={sub.id} />
        <button>Keep subscription</button>
      </form>
    {:else}
      <form action={stripe.cancel}>
        <input type="hidden" name="subscription" value={sub.id} />
        <button>Cancel at period end</button>
      </form>
    {/if}
  {/if}
{/each}
```

Both actions check ownership. Scheduled cancellation preserves the current period. Restore before it ends.

## Credit packs

Map each one-time price to 1–1,000,000,000 credits. Run `migrate` before checkout.

```sh
ZIDREN_STRIPE_PLANS="pack:payment:price_PACK"
ZIDREN_STRIPE_CREDITS="pack=100"
```

Use `stripe.checkout` or `checkout_plan("pack")` to record orders. Low-level Checkout needs custom fulfillment. Use one fixed price and currency.

```zidren
{#if auth.signed_in}
  <p>Credit balance: {payments.credits}</p>
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pack" />
    <button>Buy a credit pack</button>
  </form>
{/if}
```

Subscribe to `checkout.session.completed`, `checkout.session.async_payment_succeeded` and `charge.refunded` through a [signed webhook](#signed-webhooks). Zidren verifies the customer, mode, currency, single item, discounts and total. A positive total requires a matching PaymentIntent. A verified full discount can settle at zero.

Each session grants credits once, before the application webhook runs.

```rust
let payments = ctx.payments();
let operation = format!("export:{}", export_id);
let charged = payments.spend_credits(5, &operation)?;
```

Set costs on the server. A new debit returns `true`. Reusing the operation ID and cost returns `false`. Never fulfill a replay twice. Changed costs and insufficient funds fail validation.

A full refund reverses one pack even if received before payment. Spent credits can leave a negative balance. New purchases repay it first. Handle partial refunds and disputes explicitly.

## Refunds

Run `migrate` and authorize trusted staff by user ID and exact verified email. Organization roles alone grant no merchant rights.

```sh
ZIDREN_STRIPE_OPERATORS="42:billing@example.org,73:support@example.org"
```

Use a protected POST with CSRF checks and confirmation. Verify the case and obtain the customer, PaymentIntent, approved amount and operation ID from trusted server records.

Keep a unique operation ID (up to 255 bytes) per write across operators and retries. Changed parameters fail. After 23 hours, check Stripe before replacing an unresolved write. Preserve the operations table across deploys.

```rust
use zidren_actions::{Context, Refund, Result};

fn refund_order(ctx: &Context, buyer: i64, intent: &str, case: &str) -> Result<Refund> {
    let merchant = ctx.stripe().merchant_user(buyer)?;
    merchant.refund(intent, Some(500), &format!("refund:{case}"))
}
```

`Some(500)` refunds 500 minor units. `None` requests the remaining amount. Disputed charges are blocked. For organizations, select `merchant_organization(&organization_id)?`.

Check `merchant.get_refund(&refund.id)?`. Creation can leave a pending or failed refund. Subscribe to `refund.created`, `refund.updated`, `refund.failed` and `charge.refunded`. Keep the operation ledger, reuse IDs on retries and check Stripe before replacing an uncertain operation. Retries stop after 23 hours.

## Disputes

Use an authorized merchant, load the `du_…` dispute and check the deadline. Stage up to 20,000 bytes of text with `stage_evidence`.

```rust
let merchant = ctx.stripe().merchant_user(buyer_id)?;
let dispute = merchant.dispute(&dispute_id)?;
let deadline = dispute.evidence_details.due_by;
let draft = merchant.stage_evidence(&dispute.id, &proof, &draft_operation)?;
```

Review all evidence in Stripe before submitting.

| Decision | Rust call |
| --- | --- |
| [Submit staged evidence to the bank](https://docs.stripe.com/api/disputes/update) | `merchant.submit_evidence(&dispute_id, &submit_operation)?` |
| [Accept the dispute as lost](https://docs.stripe.com/api/disputes/close) | `merchant.accept_dispute(&dispute_id, &accept_operation)?` |

Subscribe to `charge.dispute.created`, `charge.dispute.updated`, `charge.dispute.closed`, `charge.dispute.funds_withdrawn` and `charge.dispute.funds_reinstated`. Read `event.dispute()?` and fetch current state before acting. Disputes leave credits unchanged.

## Invoice history

Use `stripe.invoices` for up to ten recent invoices. Accounts without a linked customer see an empty list. Try `/invoices` in the billing demo.

```zidren
{#each stripe.invoices as invoice (invoice.id)}
  <p>{invoice.number} / {invoice.formatted_total} / {invoice.status}</p>
  {#if invoice.can_open}
    <form action={stripe.invoice}>
      <input type="hidden" name="invoice" value={invoice.id} />
      <button>View invoice</button>
    </form>
  {/if}
  {#if invoice.can_download}
    <form action={stripe.invoice_pdf}>
      <input type="hidden" name="invoice" value={invoice.id} />
      <button>Download PDF</button>
    </form>
  {/if}
{:else}
  <p>No finalized invoices yet.</p>
{/each}
```

```rust
use zidren_actions::{Context, InvoicePage, Result};

pub fn get(ctx: &Context) -> Result<InvoicePage> {
    ctx.stripe().invoices(10, ctx.query.get("after"))
}
```

Resolve `invoice_url(id)?` and `invoice_pdf(id)?` on demand. Check ownership and keep private links out of logs and shared caches.

## Plan access and limits

Use `payments.has_plan("pro")` or `payments.plans` for personal plans. Signed-out users and guests see no plans.

```zidren
{#if payments.has_plan("pro")}
  <a href="/projects">Open projects</a>
{:else}
  <a href="/billing">See plans</a>
{/if}
```

Enforce access in the Rust handler as well.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let payments = ctx.payments();
    payments.require_plan("pro")?;
    Ok(json!({"projects": payments.limit("projects")?}))
}
```

```rust
let used = 9; // Read actual usage from your database.
ctx.payments().check_limit("projects", used)?;
```

Set `ZIDREN_PLAN_LIMITS="basic.projects=1,pro.projects=10"`. The highest matching limit wins. A missing rule returns `None`. Zero is valid.

Missing access returns 403. Reaching a limit returns 422. A check reserves no capacity. Enforce limits in the same transaction or conditional write as insertion.

## Trials and plan changes

Set `ZIDREN_STRIPE_TRIALS="pro=14"` for a 14-day trial. Use 1–730 days per recurring alias. Built-in Checkout and `checkout_plan` skip trials for returning subscribers, including canceled accounts.

```zidren
<form action={stripe.change_plan}>
  <input type="hidden" name="subscription" value={sub.id} />
  <input type="hidden" name="plan" value="basic" />
  <button>Review Basic</button>
</form>
```

Restore scheduled cancellations before switching. Plan changes require ownership and one active or trialing item with a quantity. Stripe preserves that quantity. Access changes after synchronization.

## Organization billing

Template helpers use personal billing. In Rust, select the organization that owns the resource explicitly.

```rust
let access = ctx.payments().organization(&organization_id)?;
access.require_plan("pro")?;
access.check_limit("projects", used)?;
```

Members can use its plan. The owner manages billing. The organization keeps its Stripe customer after an ownership transfer.

```rust
let billing = ctx.stripe().organization(&organization_id)?;
let portal = billing.billing_portal()?;
```

Resolve webhook ownership with `event.organization_id(ctx)?`.

## Rust API

Save this authenticated endpoint in `app/routes/api/checkout/api.rs`. Authorize and rate-limit purchases. Reuse one attempt ID per purchase on retries.

```rust
use zidren_actions::{CheckoutSession, Context, Result};

pub fn call(ctx: &Context, attempt: String) -> Result<CheckoutSession> {
    ctx.stripe().idempotency_key(&attempt)?.checkout_plan("pack")
}
```

| Method | Behavior |
| --- | --- |
| `checkout_plan("pro")` | Start configured Checkout and return `id` and `url` |
| `checkout(price, StripeMode::Payment, 2, success, cancel)` | Choose a server-owned price and quantity from 1 to 10000. Use `StripeMode::Subscription` for recurring prices |
| `billing_portal()` or `portal(return_url)` | Create a hosted portal session for this account |
| `subscriptions()` | Fetch all pages of subscriptions from Stripe |
| `cancel_subscription(id, true)` | Schedule cancellation at period end |
| `cancel_subscription(id, false)` | Cancel immediately. Require explicit confirmation in your app |
| `invoices(10, None)` | Read a page of finalized invoice summaries |
| `invoice_url(id)` or `invoice_pdf(id)` | Retrieve a private link for an owned invoice |
| `change_plan(id, "basic")` | Review a change to another configured recurring price |
| `organization(id)?` | Manage billing for the active organization as its owner |
| `restore_subscription(id)` | Clear a scheduled cancellation |

Built-in forms reuse the attempt on resubmission. Pass `idempotency_key` explicitly in custom Rust calls to retry safely.

## Signed webhooks

Register `https://your-domain.example/webhooks/stripe` as a snapshot event destination. Use its signing secret. Save the handler in `app/routes/webhooks/stripe/api.rs`. Allow this POST through middleware without a browser session. Keep `post` and `call` on separate routes.

```rust
use zidren_actions::{Context, Data, Result, StripeEvent, json};

pub fn webhook(ctx: &Context, event: StripeEvent) -> Result<Data> {
    let session = &event.data.object;
    if matches!(
        event.event_type.as_str(),
        "checkout.session.completed" | "checkout.session.async_payment_succeeded"
    ) && session["payment_status"] == "paid"
        && let Some(user) = event.user_id(ctx)?
        && let Some(id) = session["id"].as_str()
    {
        ctx.db.execute(
            "INSERT INTO billing_receipts(session_id,user_id) VALUES(?1,?2)
             ON CONFLICT(session_id) DO NOTHING",
            (id, user),
        )?;
    }
    Ok(json!({"received": true}))
}
```

Create `database/migrations/001_receipts.sql` for the SQLite receipt example.

```sql
CREATE TABLE billing_receipts (
    session_id TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE
);
```

Zidren verifies the raw-body signature, five-minute timestamp window and test or live mode. Limit requests to 64 KiB. Webhooks use no session or CSRF token.

Zidren deduplicates successful event IDs. Failed handlers release the claim for retry. Abandoned claims expire after five minutes. Deduplicate fulfillment by order as well.

Verify items, amount, currency, customer and payment state against your order before [fulfillment](https://docs.stripe.com/checkout/fulfillment).

## Subscription synchronization

Register `checkout.session.completed`, `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`, `customer.subscription.paused`, `customer.subscription.resumed`, `invoice.paid`, `invoice.payment_failed` and `customer.deleted`. Also register `checkout.session.async_payment_succeeded` for delayed purchases.

For mapped customers, Zidren refreshes the local snapshot before your handler on subscription events, completed subscription Checkout and the two invoice events. It reads current Stripe state because [events can arrive out of order](https://docs.stripe.com/webhooks#event-ordering). Customer deletion removes the mapping and snapshot. Only the server stores the snapshot.

`stripe.subscriptions` and `ctx.stripe().subscriptions()?` refresh from Stripe. Plan checks use the local snapshot for up to an hour, then refresh on demand. A missed webhook can delay a change until the next refresh. Expired periods and trial dates are checked on each read. A failed refresh invalidates the snapshot, so a later check must refresh successfully before granting access. Retry failed webhook deliveries. An already open page reflects changes on its next server render.
