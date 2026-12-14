# Stripe payments

Use `stripe.checkout` and `stripe.portal` in a Zidren page or `ctx.stripe()` in Rust. Zidren bundles the client, creates a customer on first checkout or portal access and links it to the signed-in account. Guest sessions cannot use billing.

## Try the demo

Open `examples/billing` in the framework repository. The demo uses SQLite and listens on [localhost port 3016](http://localhost:3016/). Run `zidren dev` and create an account. Without a secret key, the page displays setup instructions.

In a Stripe sandbox, create a recurring Price for Pro and a one-time Price for the credit pack. Enable the [customer portal](https://docs.stripe.com/customer-management) and choose which plan changes customers may make. Run the [Stripe CLI](https://docs.stripe.com/webhooks) in another terminal for local webhook delivery.

```shellscript
stripe listen --forward-to localhost:3016/webhooks/stripe
```

Set these **server process** environment variables before starting Zidren. Replace the sample values with your sandbox key, the signing secret printed by the listener and your actual Price IDs.

```powershell
$env:STRIPE_SECRET_KEY = "sk_test_REPLACE_ME"
$env:STRIPE_WEBHOOK_SECRET = "whsec_REPLACE_ME"
$env:ZIDREN_STRIPE_PLANS = "pro:subscription:price_PRO,pack:payment:price_PACK"
$env:ZIDREN_STRIPE_RETURN_URL = "http://localhost:3016/"
zidren dev
```

Choose **Buy a credit pack**, complete hosted Checkout in test mode and return to the page. After Stripe delivers a paid event, reload to see the confirmed checkout count. Choose **Subscribe to Pro** to try scheduled cancellation, restoration and the portal.

## Configure plans

Each comma-separated entry in `ZIDREN_STRIPE_PLANS` follows `alias:mode:price_id`. Choose a unique alias using letters, digits, underscores or hyphens. Use `payment` for one-time purchases and `subscription` for recurring prices. Built-in forms sell one unit.

`ZIDREN_STRIPE_RETURN_URL` is the destination after leaving Checkout or the portal. Optionally set `ZIDREN_STRIPE_SUCCESS_URL` to a separate destination after Checkout succeeds. Use absolute HTTPS URLs. Loopback HTTP works for local development. Built-in forms support the standard `checkout.stripe.com` and `billing.stripe.com` hosted pages.

Keep credentials in server configuration. Use the same Stripe account and mode for prices, portal settings, API keys and webhook signing secrets. Use separate databases for separate Stripe accounts. Before upgrading a deployed app, run the rebuilt executable with `migrate` to add the customer mapping and event tables. They follow Zidren's identity storage setting.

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

> A redirect alone cannot establish payment. Before granting access, verify the purchased items, amount, currency, customer and payment state against your order. See [Stripe's fulfillment guide](https://docs.stripe.com/checkout/fulfillment). The demo records receipts only.

For recurring access, handle `customer.subscription.created`, `customer.subscription.updated`, `customer.subscription.deleted`, `invoice.paid` and `invoice.payment_failed` according to your access policy. Reconcile with the latest subscription state when events arrive out of order. Zidren reads subscriptions directly from Stripe and leaves product entitlements to your app.
