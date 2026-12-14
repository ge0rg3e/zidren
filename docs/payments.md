# Stripe payments

Use `stripe.checkout` and `stripe.portal` in a Zidren page or `ctx.stripe()` in Rust. Zidren bundles the client, creates a customer on first checkout or portal access and links it to the signed-in account. Guest sessions cannot use billing.

## Try the demo

Open `examples/billing` in the framework repository. The demo uses SQLite and listens on [localhost port 3016](http://localhost:3016/). Run `zidren dev` and create an account. Without a secret key, the page displays setup instructions.

In a Stripe sandbox, create recurring Prices for Pro and Basic and a one-time Price for the credit pack. Enable the [customer portal](https://docs.stripe.com/customer-management) and choose which plan changes customers may make. Run the [Stripe CLI](https://docs.stripe.com/webhooks) in another terminal for local webhook delivery.

```shellscript
stripe listen --forward-to localhost:3016/webhooks/stripe
```

Set these **server process** environment variables before starting Zidren. Replace the sample values with your sandbox key, the signing secret printed by the listener and your actual Price IDs.

```powershell
$env:STRIPE_SECRET_KEY = "sk_test_REPLACE_ME"
$env:STRIPE_WEBHOOK_SECRET = "whsec_REPLACE_ME"
$env:ZIDREN_STRIPE_PLANS = "pro:subscription:price_PRO,basic:subscription:price_BASIC,pack:payment:price_PACK"
$env:ZIDREN_STRIPE_TRIALS = "pro=14"
$env:ZIDREN_STRIPE_CREDITS = "pack=100"
$env:ZIDREN_PLAN_LIMITS = "pro.projects=10"
$env:ZIDREN_STRIPE_RETURN_URL = "http://localhost:3016/"
zidren dev
```

Choose **Buy a credit pack**, complete hosted Checkout in test mode and return to the page. After Stripe delivers a paid event, reload to see the new balance. Choose **Use one credit** to update the balance in place. Choose **Subscribe to Pro** to try a trial, scheduled cancellation and restoration. Create a project in the Pro workspace. Visit `/api/pro` to check the remaining capacity. The endpoint returns 403 without Pro and 422 at the project limit. Switch to Basic through the portal to check that access ends when the change becomes effective.

## Configure plans

Each comma-separated entry in `ZIDREN_STRIPE_PLANS` follows `alias:mode:price_id`. Choose a unique alias using letters, digits, underscores or hyphens. Use `payment` for one-time purchases and `subscription` for recurring prices. Built-in forms sell one unit.

`ZIDREN_STRIPE_RETURN_URL` is the destination after leaving Checkout or the portal. Optionally set `ZIDREN_STRIPE_SUCCESS_URL` to a separate destination after Checkout succeeds. Use absolute HTTPS URLs. Loopback HTTP works for local development. Built-in forms support the standard `checkout.stripe.com` and `billing.stripe.com` hosted pages.

Keep credentials in server configuration. Use the same Stripe account and mode for prices, portal settings, API keys and webhook signing secrets. Use separate databases for separate Stripe accounts. Before upgrading a deployed app, run the rebuilt executable with `migrate` to add the customer, subscription snapshot, trial, credit, merchant operation and event tables. They follow Zidren's identity storage setting.

## Checkout and portal

Add the following to a page with account sign-in. Zidren registers the actions used by the page and its components. The server selects the price and return URLs from configuration and looks up the customer from the current session. Each built-in billing action permits eight attempts per account per five minutes.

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

All configured aliases are available to signed-in non-guest users of a checkout form. For restricted plans, use your own Rust action and check permissions there. The subscription shortcut checks for an existing subscription and directs the customer to manage it in the portal. Independent pending Checkout sessions can still race. Enforce any strict one-subscription rule in your order workflow.

## Promotion codes and coupons

Create [coupons and promotion codes in Stripe](https://docs.stripe.com/payments/checkout/discounts). Set a single discount rule per plan on the server. With the three aliases from the demo, you could use the following configuration after replacing the two example IDs.

```powershell
$env:ZIDREN_STRIPE_DISCOUNTS = "pro=codes,basic=coupon:launch-25,pack=promotion:promo_EXAMPLE"
```

| Rule | Checkout experience |
| --- | --- |
| `pro=codes` | Customers enter a public code on Stripe's hosted page |
| `basic=coupon:launch-25` | Stripe applies the specified coupon ID automatically |
| `pack=promotion:promo_EXAMPLE` | Stripe applies a specific promotion code by its internal ID |

Omit a plan to leave discounts disabled. Duplicate rules and unknown plans fail configuration checks. Both `stripe.checkout` and `ctx.stripe().checkout_plan("pro")?` use these rules, including trial and organization checkout. Low-level `checkout` and portal plan changes are separate. Browser fields cannot override a rule.

Every signed-in buyer can request any configured alias through a built-in checkout form. Restrict eligible products, customers, dates and redemption counts in Stripe. Keep private offers off public aliases. Review the final amount on Stripe before paying. For a pending trial, finish or wait for expiry before changing its discount.

## List and manage subscriptions

Use `stripe.subscriptions` directly in a page or component. Zidren loads the list on routes that read it. Signed-out users, guests, unconfigured apps and accounts without a Stripe customer get an empty list without a Stripe request.

For custom Rust loaders, call `ctx.stripe().subscriptions()?` after checking the session. The result includes historical subscriptions. Inspect `status`, `cancel_at_period_end` and `items.data` with each item's `price.id` and `quantity`. The serialized result omits the Stripe customer identifier.

Use the list in `app/routes/billing/page.zidren`. Both actions verify subscription ownership on the server. Scheduling a cancellation keeps the current period in place. Restoration clears a pending cancellation before the subscription ends.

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

## Credit packs

Sell units for features such as exports or image processing. Map a one-time price to a positive number of credits in server configuration. Rebuild the app and run its `migrate` command before accepting payments.

```powershell
$env:ZIDREN_STRIPE_PLANS = "pack:payment:price_PACK"
$env:ZIDREN_STRIPE_CREDITS = "pack=100"
```

Use comma-separated entries for multiple packs. Choose 1 to 1,000,000,000 credits per pack. Only `stripe.checkout` and `checkout_plan("pack")` record orders. The low-level `checkout` method leaves fulfillment to your application. Use one fixed price in one currency. A server-applied discount fixes the initial total. For a code entered during Checkout, the Stripe session and single line item must account for the entire reduction. A fully discounted order must show a verified discount and zero total. Currency changes fail verification.

```zidren
{#if auth.signed_in}
  <p>Credit balance: {payments.credits}</p>
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pack" />
    <button>Buy a credit pack</button>
  </form>
{/if}
```

Install a [signed webhook](#signed-webhooks) and subscribe to `checkout.session.completed`, `checkout.session.async_payment_succeeded` and `charge.refunded`. For a paid or fully discounted order, Zidren retrieves the [Checkout Session](https://docs.stripe.com/api/checkout/sessions/object) with line items. It verifies the customer, mode, currency, total, single price and matching PaymentIntent for a positive total. A fully discounted session can complete without a PaymentIntent. Each session can grant credits once. The credit transaction commits before your application webhook runs. Retrying a failed handler cannot grant another pack.

Read `ctx.payments().credits()?` for the balance or `ctx.payments().pack_credits("pack")?` for the configured pack size. The latter returns `None` for an alias without credits. The balance is local to the Stripe customer and test or live mode. Deleting a Stripe customer disconnects that balance.

```rust
let payments = ctx.payments();
let operation = format!("export:{}", export_id);
let charged = payments.spend_credits(5, &operation)?;
```

Choose the cost on the server and use a stable, unique ID for an authorized business operation. A new debit returns `true`. The same operation and amount return `false` without a second charge. A changed cost or insufficient balance returns a validation error. The balance check and debit share a transaction. Store job state separately so you can resume failed jobs without billing twice. A replay must never grant a second export.

To use a shared balance, select `ctx.payments().organization(id)?`. Members of the active organization can spend its credits. The owner purchases packs through `ctx.stripe().organization(id)?.checkout_plan("pack")?`.

A full refund reverses one pack, even if its webhook arrives before the payment event. Previously spent credits can leave a negative balance. New purchases repay that balance first. Handle partial refunds and disputes in your application according to your policy.

## Refunds

Rebuild your application and run the executable with `migrate` to install the merchant operations table. By default nobody has merchant access. Allow only trusted staff by pairing each existing Zidren user ID with its verified email address in server configuration. Use the exact email stored on the account.

```powershell
$env:ZIDREN_STRIPE_OPERATORS = "42:billing@example.org,73:support@example.org"
```

Operators can act across customer accounts. Zidren checks the signed-in session and verified identity. Organization roles alone never grant these rights. Use a protected POST handler with CSRF protection, require confirmation and authorize the support case before calling the API. Read the customer, PaymentIntent, approved amount and operation ID from trusted server records. Never let a browser supply arbitrary refund instructions.

```rust
use zidren_actions::{Context, Refund, Result};

fn refund_order(ctx: &Context, buyer: i64, intent: &str, case: &str) -> Result<Refund> {
    let merchant = ctx.stripe().merchant_user(buyer)?;
    merchant.refund(intent, Some(500), &format!("refund:{case}"))
}
```

Use `Some(500)` for 500 minor currency units or `None` for the entire remaining amount. For organization purchases select `ctx.stripe().merchant_organization(&organization_id)?`. Zidren checks the PaymentIntent, latest charge, customer, test or live mode, payment status and remaining balance before requesting a [Stripe refund](https://docs.stripe.com/api/refunds/create). Disputed charges are blocked.

Check `merchant.get_refund(&refund.id)?` for the current status. A created refund can still be pending or fail. Subscribe to `refund.created`, `refund.updated`, `refund.failed` and `charge.refunded`. Use `event.refund()?` for PaymentIntent-backed refund snapshots. The last event carries a charge and drives full credit pack reversals. Keep the subscription cancellation and partial credit refund policies in your application.

Each write needs a distinct, stable operation ID of up to 255 bytes. Reuse it for retries across operators. Zidren records a fingerprint and the result ID in identity storage. A completed retry reads current state. Changed parameters are rejected. Unresolved writes stop retrying after 23 hours, within [Stripe's idempotency window](https://docs.stripe.com/api/idempotent_requests). If a response was lost, check Stripe before starting any replacement operation. Keep the operations table across deployments.

## Disputes

Select the same authorized merchant as for refunds. Load a dispute by its `du_...` ID, check the deadline and stage text evidence for review.

```rust
let merchant = ctx.stripe().merchant_user(buyer_id)?;
let dispute = merchant.dispute(&dispute_id)?;
let deadline = dispute.evidence_details.due_by;
let draft = merchant.stage_evidence(&dispute.id, &proof, &draft_operation)?;
```

`stage_evidence` saves up to 20,000 bytes of text in Stripe's uncategorized evidence field. Review all staged evidence in Stripe, including any previously saved files. Use a separate, explicitly confirmed action and operation ID for each decision.

| Decision | Rust call |
| --- | --- |
| [Submit staged evidence to the bank](https://docs.stripe.com/api/disputes/update) | `merchant.submit_evidence(&dispute_id, &submit_operation)?` |
| [Accept the dispute as lost](https://docs.stripe.com/api/disputes/close) | `merchant.accept_dispute(&dispute_id, &accept_operation)?` |

**Accepting a dispute is irreversible.** Never call both actions. Zidren checks the linked charge, customer, mode, response status and deadline. To attach files use the Stripe Dashboard. Raw evidence, metadata and private customer details stay out of the serialized summaries.

Subscribe to `charge.dispute.created`, `charge.dispute.updated`, `charge.dispute.closed`, `charge.dispute.funds_withdrawn` and `charge.dispute.funds_reinstated`. Read `event.dispute()?` in your signed webhook. For dispute and refund events, `event.user_id(ctx)?` and `event.organization_id(ctx)?` resolve ownership through the Stripe charge. Events can arrive out of order. Fetch current state before acting. Disputes do not automatically change credit balances.

The billing demo shows the last five signed refund and dispute notifications for the current personal account in arrival order. Merchant writes stay out of the customer demo.

## Invoice history

Open `/invoices` in the billing demo after Stripe finalizes an invoice. List recent invoices with `stripe.invoices`. Zidren fetches up to ten entries on routes using this field. Signed-out users, guests, unconfigured apps and accounts without a Stripe customer see an empty list.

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

The summary includes `id`, nullable `number`, `status`, `created` in Unix seconds, `currency`, `total`, `amount_paid` and `amount_remaining`. Amounts use Stripe's integer units. Use `formatted_total` for display. Drafts and private links stay out of the list. An invoice can be open, paid, void or uncollectible.

For pagination, use this handler in `app/routes/api/invoices/api.rs`. Read `data` from the response and pass `next` as `?after=in_...` for the next page. Stop when `next` is null.

```rust
use zidren_actions::{Context, InvoicePage, Result};

pub fn get(ctx: &Context) -> Result<InvoicePage> {
    ctx.stripe().invoices(10, ctx.query.get("after"))
}
```

Choose a [page size](https://docs.stripe.com/api/invoices/list) from 1 to 100. Filtering drafts can shorten a page. Zidren checks the cursor against the current customer and scans up to five consecutive pages of drafts before returning an error. For organization invoices, call `ctx.stripe().organization(id)?.invoices(10, None)?` as the active owner.

Each form requests a fresh link by ID. The server verifies the customer, mode, invoice ID and status again. Only HTTPS links on `invoice.stripe.com` are supported. In Rust, `invoice_url(id)?` and `invoice_pdf(id)?` return private [Stripe invoice links](https://docs.stripe.com/invoicing/hosted-invoice-page). Resolve these only on demand and keep them out of logs and shared caches.

## Plan access and limits

Use `payments.has_plan("pro")` for the current personal account. `payments.plans` is a list of active aliases. Both work inside components. Signed-out users and guests see an empty list. A route that only checks plans can read the local snapshot without loading the complete subscription history into the page.

```zidren
{#if payments.has_plan("pro")}
  <a href="/projects">Open projects</a>
{:else}
  <a href="/billing">See plans</a>
{/if}
```

Protect the data in the Rust handler as well. A user can send a request directly even when the button is hidden.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn get(ctx: &Context) -> Result<Data> {
    let payments = ctx.payments();
    payments.require_plan("pro")?;
    Ok(json!({"projects": payments.limit("projects")?}))
}
```

`ctx.payments().plans()?` returns sorted aliases. `has_plan("pro")?` returns a boolean. `require_plan("pro")?` denies missing access with HTTP 403. Only configured recurring prices on current `active` or unexpired `trialing` subscriptions grant access. Each recurring price needs a unique alias. A scheduled cancellation keeps access until the effective cancellation or period end. Missing period dates, expired periods, past-due invoices reflected in `past_due` status and one-time purchases grant no access.

Set `ZIDREN_PLAN_LIMITS="basic.projects=1,pro.projects=10"`. The highest matching limit wins. `limit("projects")?` returns `None` for a missing rule. Zero is a valid limit.

```rust
let used = 9; // Read actual usage from your database.
ctx.payments().check_limit("projects", used)?;
```

`check_limit` checks room for one more item. Missing rules return HTTP 403 and reaching a limit returns HTTP 422. It does not reserve a slot. For concurrent writes, enforce the count in the same transaction or conditional write as the insertion. The demo uses a single SQLite statement in `app/routes/server.rs`.

## Trials and plan changes

`ZIDREN_STRIPE_TRIALS="pro=14"` offers a 14-day trial on a first subscription through `checkout_plan` and `stripe.checkout`. Configure 1 to 730 days per recurring alias. Customers with subscription history, including a canceled subscription, go to regular Checkout. Always let the customer review the terms. The low-level `checkout` method has no automatic trial.

Pending trials share one attempt per Stripe customer and mode. Retrying the same plan reuses its Stripe idempotency key. A different trial stays blocked while the first is pending. An abandoned session expires after an hour. Allow five more minutes before starting another trial. The trial is scoped to the Stripe customer, so apply your own account abuse controls.

For upgrades and downgrades, enable subscription updates for the target prices in your Stripe portal. Insert this form inside the subscription loop and choose a different recurring alias.

```zidren
<form action={stripe.change_plan}>
  <input type="hidden" name="subscription" value={sub.id} />
  <input type="hidden" name="plan" value="basic" />
  <button>Review Basic</button>
</form>
```

`ctx.stripe().change_plan(id, "basic")?` opens the same [Stripe confirmation flow](https://docs.stripe.com/customer-management/portal-deep-links) and returns a portal session. Zidren checks ownership, requires one active or trialing subscription item with a quantity and preserves that quantity. Restore any scheduled cancellation first. Stripe shows the cost before confirmation. Access changes after synchronization.

## Organization billing

Personal billing remains separate when the user switches organizations. Built-in forms and template helpers always use the personal account. Select the active organization explicitly in Rust using the ID of the organization that owns the requested resource.

```rust
let access = ctx.payments().organization(&organization_id)?;
access.require_plan("pro")?;
access.check_limit("projects", used)?;
```

Current members can use the organization's plan. Only its owner can manage the organization's separate Stripe customer, including after an ownership transfer.

```rust
let billing = ctx.stripe().organization(&organization_id)?;
let portal = billing.billing_portal()?;
```

Use `billing.checkout_plan("pro")?` or `billing.change_plan(id, "basic")?` in the corresponding owner actions. Webhooks can resolve the organization with `event.organization_id(ctx)?`.

## Rust API

Use `ctx.stripe()` inside an authenticated handler. For a JSON endpoint, save this example in `app/routes/api/checkout/api.rs`. The caller supplies one unique attempt ID per purchase and reuses it on a retry. Apply access checks and rate limits appropriate for your endpoint.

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

For custom Checkout calls, import `StripeMode` from `zidren_actions`. Read prices, quantities and redirect destinations from trusted server data. Each POST uses an [idempotency key](https://docs.stripe.com/api/idempotent_requests). Built-in forms reuse the attempt on resubmission of the same form. In Rust, `idempotency_key` lets you reuse the key across requests. A fresh call without an explicit key starts a fresh attempt.

## Signed webhooks

Create `app/routes/webhooks/stripe/api.rs` and register `https://your-domain.example/webhooks/stripe` as a Stripe snapshot event destination. Use the signing secret for that destination in production. Keep `post` and `call` on separate routes. Middleware still runs, so allow this route without a user session.

**POST** `/webhooks/stripe`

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

The example records a receipt in SQLite. Add this migration under `database/migrations/001_receipts.sql`.

```sql
CREATE TABLE billing_receipts (
    session_id TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE
);
```

Zidren checks the [signature over the raw body](https://docs.stripe.com/webhooks/signature), a five-minute timestamp window and the event's test or live mode before calling your handler. The API body limit is 64 KiB. Webhooks run without a browser session or CSRF token. `event.user_id(ctx)?` resolves a known `data.object.customer` string and returns `None` for an unmapped customer.

Successful deliveries are deduplicated by event ID across the identity database. A failed handler returns HTTP 500 and releases the claim for another attempt. Concurrent deliveries get a retryable error while processing. An abandoned claim can be recovered after five minutes. Keep handlers short. Make side effects idempotent by business identifier as well, since multiple event IDs can represent the same checkout.

> A redirect alone cannot establish payment. Before granting access, verify the purchased items, amount, currency, customer and payment state against your order. See [Stripe's fulfillment guide](https://docs.stripe.com/checkout/fulfillment). The demo records receipts and uses built-in fulfillment for configured credit packs.

## Subscription synchronization

Register `checkout.session.completed`, `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`, `customer.subscription.paused`, `customer.subscription.resumed`, `invoice.paid`, `invoice.payment_failed` and `customer.deleted`. Also register `checkout.session.async_payment_succeeded` for delayed purchases.

For mapped customers, Zidren refreshes the local snapshot before your handler on subscription events, completed subscription Checkout and the two invoice events. It reads current Stripe state because [events can arrive out of order](https://docs.stripe.com/webhooks#event-ordering). Customer deletion removes the mapping and snapshot. Only the server stores the snapshot.

`stripe.subscriptions` and `ctx.stripe().subscriptions()?` refresh from Stripe. Plan checks use the local snapshot for up to an hour, then refresh on demand. A missed webhook can delay a change until the next refresh. Expired periods and trial dates are checked on each read. A failed refresh invalidates the snapshot, so a later check must refresh successfully before granting access. Retry failed webhook deliveries. An already open page reflects changes on its next server render.
