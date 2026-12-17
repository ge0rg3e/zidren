# Email & Password

Use the Client examples directly in `page.zidren`. Zidren handles POST, the CSRF token and session updates. The Server examples show the equivalent calls inside a custom Rust action.

> **Public registration** A form using `auth.sign_up_email` enables registration on every route that includes it, even inside a conditional or shared component. For invitation-only signup, use a custom action that checks the invitation before creating the account.

## Sign up

Registration creates an account and signs it in immediately. Start from an anonymous session.

**POST** Current page

**Client**

```zidren
<form action={auth.sign_up_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="new-password" required /></label>
  <button>Create account</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_up_email(&email, &password)?;
let session = ctx.auth().get_session()?;
```

| Parameter | Rust type | Requirement |
| --- | --- | --- |
| `email` | `&str` | Required. A valid, unique email address |
| `password` | `&str` | Required. At least 12 characters and at most 512 bytes |

The server trims and lowercases the email and hashes passwords with Argon2id. Registration and login share a limit of eight attempts per email in five minutes.

## Sign in

Pass the email and password from the form. For accounts with [two-factor authentication](/docs/authentication/two-factor.md#sign-in-with-a-code), include the `code` field too. Keep credentials out of URLs and logs.

**POST** Current page

**Client**

```zidren
<form action={auth.sign_in_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_in_email(&email, &password)?;
let session = ctx.auth().get_session()?;
```

After sign-in, `auth.signed_in` becomes true. Validation messages appear in `form.error`. Use the same error text for an unknown account and an incorrect password.

## Sign out

**POST** Current page

**Client**

```zidren
<form action={auth.sign_out}>
  <button>Sign out</button>
</form>
```

**Server**

```rust
ctx.auth_mut().sign_out()?;
```

Sign-out rotates the session cookie. The page sees `auth.signed_in` become false and the [server session](/docs/authentication.md#read-the-session) becomes `None`. Signing out of a guest workspace also deletes its temporary records.

## Change password

Offer this form to signed-in users who have a password. Guest and social-only accounts have `auth.session.has_password` set to false. Users who forgot their password can [request a reset code](/docs/sessions.md#reset-a-forgotten-password).

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.has_password}
    <form action={auth.change_password}>
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      <label>New password
        <input type="password" name="new_password" autocomplete="new-password" minlength="12" required />
      </label>
      <button>Change password</button>
    </form>
    {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
    {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {/if}
{/if}
```

**Server**

```rust
ctx.auth_mut().change_password(&current_password, &new_password)?;
```

Zidren checks the current password and requires a different password of at least 12 characters and at most 512 bytes. To check a second entry in the built-in form, include an optional `confirmation` field. On success, the browser receives a fresh session cookie and CSRF token. All other sessions and outstanding verification and reset codes for this account are revoked. This action works without email delivery.

## Customize the server action

For a custom redirect, replace the built-in action with a named action. Place this in `page.zidren`.

```zidren
<form action={actions.login}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

Handle the submission in the adjacent `server.rs`.

```rust
use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, json};

#[derive(Deserialize)]
struct Credentials {
    email: String,
    password: String,
}

pub fn load(_ctx: &Context) -> Result<Data> {
    Ok(json!({}))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    if name != "login" {
        return Err(Error::NotFound);
    }
    let input: Credentials = form.parse()?;
    ctx.auth_mut().sign_in_email(&input.email, &input.password)?;
    ctx.redirect("/")
}
```

## Email verification and recovery

Registration does not verify the email. Use [verification and reset codes](/docs/sessions.md#email-and-recovery) for password accounts, and [configure SMTP](/docs/sessions.md#production-mail) before enabling production mail. Resetting the password revokes all sessions and [passkeys](/docs/authentication/passkeys.md) for that account. Two-factor authentication stays enabled.
