# Mail and email templates

Create an email in a single `.zidren` file. Pass props from a Rust action or job and send it through the local inbox or SMTP. Email templates work without a database.

## Create a template

Run this in a Zidren project. Choose any name with 1 to 64 ASCII letters, digits, hyphens or underscores.

```sh
zidren make mail welcome
zidren dev
```

Open [the welcome preview](http://127.0.0.1:3000/_zidren/mail/welcome) on your development port. Change `app/emails/welcome.zidren`, save and refresh the preview. The generator preserves existing files. Run it again with a different name to add another email.

```zidren
<script>
  prop name = "Alex"
  prop workspace = "Zidren"
</script>

<zidren:mail subject={"Welcome to " + workspace} text={"Hello, " + name + "!"} />

<div style="font-family: Arial, sans-serif">
  <h1>Hello, {name}!</h1>
  <p>Your workspace in {workspace} is ready.</p>
</div>
```

The `subject` attribute is required. Add `text` for readers that prefer plain text. The markup below it becomes the HTML part of the message. Zidren renders the template on the server and escapes interpolated text. No browser runtime goes into the email.

## Send from Rust

Use the filename without its extension. This helper can live in `app/lib.rs`. Call it from a server action or job after checking permissions.

```rust
use zidren_actions::{HttpContext, Result, json};

pub fn welcome(ctx: &HttpContext, address: &str, name: &str) -> Result<()> {
    ctx.mail()
        .to(address)
        .send_template("welcome", json!({
            "name": name,
            "workspace": "Field notes"
        }))
}
```

The second argument can also be a Rust struct with `#[derive(serde::Serialize)]`. Pass only the fields the email needs. Top-level props must match the template. An omitted prop uses its declared default. A required prop without a value, an unexpected key or an unknown template returns an error before delivery.

Choose the template and recipient on the server. Use a verified account address or an approved destination. Protect any user-triggered send with authorization and request limits. Sending on page load can repeat on refresh or navigation.

## Dynamic props

Use objects, lists, conditions and loops just like in a page. For example, save this as `app/emails/receipt.zidren`.

```zidren
<script>
  prop customer
  prop items
  prop paid = false
</script>

<zidren:mail subject={"Receipt for " + customer.name} />
<h1>Thank you, {customer.name}!</h1>
{#each items as item}
  <p>{item.quantity} x {item.title}</p>
{:else}
  <p>No items yet.</p>
{/each}
{#if paid}<p>Payment received.</p>{/if}
```

Create `app/emails/receipt.json` next to it to supply sample data for [the receipt preview](http://127.0.0.1:3000/_zidren/mail/receipt).

```json
{
  "customer": { "name": "Alex" },
  "items": [{ "quantity": 2, "title": "Field notes" }],
  "paid": true
}
```

The preview reads the sample file on each visit. Use fictional data. Without a sample it uses an empty object, so templates with defaults work immediately. When sending, pass actual data explicitly.

```rust
ctx.mail().to(address).send_template("receipt", json!({
    "customer": { "name": "Mara" },
    "items": [{ "quantity": 1, "title": "Desk calendar" }],
    "paid": true
}))?;
```

Use strings for formatted prices and dates. The renderer accepts signed integers, booleans, text, lists and objects. Keep styles inline for email clients or add a scoped `<style>` block at the end. Use absolute HTTPS links and validate any dynamic URL. Interactive bindings, events, external scripts, form actions and imports of page components are unavailable in email templates.

## Try the demo

From the framework checkout, run the [mail example](https://github.com/zidren-lab/zidren/tree/main/examples/mail).

```sh
cd examples/mail
zidren dev
```

Open [localhost:3022](http://127.0.0.1:3022/). Edit the name, choose immediate delivery or a background job and click **Send preview**. Run `zidren mail` in another terminal in the example directory. The demo sends only to the local inbox. Open the [welcome](http://127.0.0.1:3022/_zidren/mail/welcome) and [receipt](http://127.0.0.1:3022/_zidren/mail/receipt) templates to see their sample props.

## Local inbox

- `zidren dev` on loopback captures messages in `.zidren/mail/` and ignores SMTP credentials. Development delivery is off on other bind addresses.
- `zidren mail` shows application and account messages from the last 15 minutes. A subsequent delivery removes expired previews. Keep the directory private because account emails may contain verification codes.
- `/_zidren/mail/<name>` renders only the selected template with sample props on loopback in development. It never sends mail or serves inbox files. External images and scripts are blocked in this preview.
- `ctx.mail_enabled()` reports whether a transport is configured. `ctx.mail_preview()` identifies the local inbox. Production builds embed the compiled templates. Rebuild the app after editing them.

## Direct messages

Send a one-off message without a template. Supply text, trusted HTML or both. Use `zidren_actions::escape_html` when interpolating untrusted text into hand-written HTML.

```rust
ctx.mail()
    .to("alex@example.org")
    .reply_to("support@example.org")
    .subject("Your export is ready")
    .text("Download your report from the dashboard.")
    .html("<p>Download your report from the dashboard.</p>")
    .send()?;
```

Send to one bare email address per message. Subjects must be one line of 1 to 255 bytes. Text and HTML together may use up to 256 KiB. When using `send_template`, `subject()` and `text()` override the template values. The template supplies the HTML.

## SMTP delivery

Set the following environment variables for the production server and any workers. With none set, delivery is disabled. Partial configuration fails at startup.

| Variable | Value |
| --- | --- |
| `ZIDREN_SMTP_HOST` | SMTP hostname without scheme or port |
| `ZIDREN_SMTP_USER` | SMTP username |
| `ZIDREN_SMTP_PASSWORD` | SMTP password or provider credential |
| `ZIDREN_MAIL_FROM` | Bare sender address authorized by the provider |
| `ZIDREN_SMTP_TLS` | Optional. `implicit` uses TLS from connect on port 465. `starttls` requires a TLS upgrade on port 587 |
| `ZIDREN_SMTP_PORT` | Optional port override from 1 to 65535 |
| `ZIDREN_SMTP_CA` | Optional path to an additional trusted PEM certificate for a private relay |

Keep credentials outside source control and browser code. Both modes verify the relay certificate. Application sends wait for SMTP acceptance. Acceptance does not guarantee inbox delivery. A rejected message returns an error. For slower operations, send inside a [background job](/docs/jobs.md) and propagate errors with `?` for retries. A retry after an interrupted connection can send a duplicate. Pass record IDs to durable jobs and reload the data before sending.

Account verification, password recovery and invitations keep their own bounded, in-process queue. They use the same SMTP configuration. Custom templates apply to explicit `send_template` calls.

When the web server or a worker receives Ctrl+C or SIGTERM, it stops accepting new account emails and drains messages already accepted by the mail queue before exiting. Keep the supervisor's shutdown timeout longer than the SMTP connection timeout when account emails must be delivered during a deploy.
