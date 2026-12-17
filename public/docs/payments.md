# Payments

Connect a payment provider to a Zidren account. Customers can pay once, start a subscription and manage their billing details. Build the page in `.zidren` and handle payment events in Rust.

## Providers

| Provider | Supported flows | Setup |
| --- | --- | --- |
| [Stripe](/docs/payments/stripe.md) | Checkout, trials, plan changes, organization billing and signed webhooks | [Configure Stripe](/docs/payments/stripe.md#try-the-demo) |

## Try the demo

Run `zidren dev` in `examples/billing` and open [localhost port 3016](http://127.0.0.1:3016/). Follow the [Stripe sandbox setup](/docs/payments/stripe.md#try-the-demo) to try the full checkout flow.

## Configure plans

Define each plan on the server with an alias, payment mode and Price ID. See [plan configuration](/docs/payments/stripe.md#configure-plans) for environment variables and return URLs.

## Checkout and portal

Offer a checkout button to signed-in customers. Choose the price, currency and return URLs on the server. The page sends a plan alias.

**Client**

```zidren
{#if auth.signed_in}
  <form action={stripe.checkout}>
    <input type="hidden" name="plan" value="pro" />
    <button>Subscribe to Pro</button>
  </form>
  <form action={stripe.portal}>
    <button>Manage billing</button>
  </form>
{/if}
```

**Server**

```rust
use zidren_actions::{CheckoutSession, Context, Result};

pub fn call(ctx: &Context, attempt: String) -> Result<CheckoutSession> {
    ctx.stripe().idempotency_key(&attempt)?.checkout_plan("pro")
}
```

Built-in forms handle submission and redirect to the hosted page automatically. The Server tab shows an optional custom API handler for applications with their own checkout UI. See [Checkout and portal forms](/docs/payments/stripe.md#checkout-and-portal).

## List and manage subscriptions

Display the current account's subscriptions using `stripe.subscriptions`. Customers can [schedule a cancellation or restore a subscription](/docs/payments/stripe.md#list-and-manage-subscriptions) before the billing period ends.

## Promotion codes and coupons

Enable customer-entered codes with `ZIDREN_STRIPE_DISCOUNTS="pro=codes"` or apply a coupon or promotion automatically. See [discount rules](/docs/payments/stripe.md#promotion-codes-and-coupons).

## Refunds and disputes

[Refund a payment](/docs/payments/stripe.md#refunds) in full or in part, track status and [manage disputes](/docs/payments/stripe.md#disputes) from Rust. These operations require a verified merchant operator. The billing demo shows recent notifications to customers.

## Credit packs

Set `ZIDREN_STRIPE_CREDITS="pack=100"` for a one-time checkout alias. Show the balance using `payments.credits` and debit it with `ctx.payments().spend_credits(5, &operation)?`. See [verified fulfillment, retries and refunds](/docs/payments/stripe.md#credit-packs).

## Invoice history

Use `stripe.invoices` to show recent invoices. Add `stripe.invoice` and `stripe.invoice_pdf` forms to open an invoice or download a PDF after an ownership check. See [invoice actions and pagination](/docs/payments/stripe.md#invoice-history).

## Plan access and limits

Use `payments.has_plan("pro")` to show a feature to personal subscribers. Check the same requirement inside every protected server handler.

```zidren
{#if payments.has_plan("pro")}
  <a href="/projects">Open projects</a>
{/if}
```

```rust
ctx.payments().require_plan("pro")?;
ctx.payments().check_limit("projects", used)?;
```

Set `ZIDREN_PLAN_LIMITS="pro.projects=10"`. Read the current usage from the database. The check tests capacity for one more item. See [limits and concurrent writes](/docs/payments/stripe.md#plan-access-and-limits).

## Trials and plan changes

Offer a trial with `ZIDREN_STRIPE_TRIALS="pro=14"`. Use `stripe.change_plan` to send the customer to Stripe to review an upgrade or downgrade. See [trial eligibility and confirmation](/docs/payments/stripe.md#trials-and-plan-changes).

## Organization billing

Members can use the active organization's plan with `ctx.payments().organization(id)?`. Only its owner can manage billing through `ctx.stripe().organization(id)?`. [Keep personal and organization billing separate](/docs/payments/stripe.md#organization-billing).

## Rust API

Use `ctx.stripe()` for custom billing rules. The [Stripe Rust API](/docs/payments/stripe.md#rust-api) covers prices, quantities, retries and subscription ownership.

## Signed webhooks

Configure [subscription synchronization](/docs/payments/stripe.md#subscription-synchronization) to keep local plan access current. Use [verified events](/docs/payments/stripe.md#signed-webhooks) to record successful purchases. A customer can close the checkout tab before returning to your site, so grant access only after checking the payment on the server.
