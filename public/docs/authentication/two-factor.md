# Two-factor authentication

Add a time-based code to email and password sign-in. A user can pair an authenticator app by scanning a QR code or entering a setup key. Each account also gets eight single-use recovery codes. Guest and social-only accounts cannot enroll.

## Try it locally

Run `zidren dev` in `examples/auth`. Register a password account, open **Two-factor authentication** and enter your password. Scan the QR code in your authenticator app. Confirm with a six-digit code and save the recovery codes somewhere private.

Sign out and wait for the authenticator to display a new code. Enter your email, password and the new code together. A code used for setup cannot be used again.

## Configure the server

On loopback with local SQLite identities, `zidren dev` creates a private development key in `.zidren/2fa.key` when a template declares `auth.begin_two_factor` and no key is configured. Restart the dev server after first adding the setup form. Keep this file and the database together across restarts and out of version control.

For production or [remote identities](/docs/orm.md#unified-storage), generate 32 random bytes once. Store them as 64 lowercase hexadecimal characters in your secret manager. Set `ZIDREN_2FA_KEY` to that value on every instance. Configure HTTPS and run the new binary's `migrate` command before serving requests.

> **Keep the key stable** Back up the key separately from the database. Changing or losing it can prevent sign-in. Startup checks the key against an existing enrollment when available. Without a key, a new production installation leaves setup disabled.

## Sign in with a code

Update the login form before allowing enrollment. The optional `code` field accepts an authenticator code or an unused recovery code. A password alone cannot start a session once the account has enrolled.

**Client**

```zidren
<form action={auth.sign_in_email}>
  <label>Email <input type="email" name="email" autocomplete="username" required /></label>
  <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
  {#if auth.two_factor_available}
    <label>Authenticator or recovery code
      <input name="code" autocomplete="one-time-code" spellcheck="false" />
    </label>
  {/if}
  <button>Sign in</button>
</form>
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
ctx.auth_mut().sign_in_email_with_code(&email, &password, &code)?;
```

Pass an empty string when the user leaves the field blank. The optional JSON endpoint `POST /_zidren/auth/sign-in/email` accepts the same three fields. Failed checks count toward the sign-in attempt limit. Password resets leave the second factor enabled.

## Pair an authenticator

Put both setup forms and the recovery code list on the same account page. The first action checks the current password and starts a ten-minute setup bound to this session. The second verifies an authenticator code before activation. Zidren generates the QR path on the server. Keep analytics, third-party scripts and session recording off this page.

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.has_password && auth.two_factor_available}
    {#if auth.session.two_factor_enabled}
      <p>Two-factor authentication is on.</p>
      {#each auth.recovery_codes as code}
        <p><code>{code}</code></p>
      {/each}
    {:else}
      {#if auth.two_factor_setup.pending}
        <svg width="256" height="256" viewBox={auth.two_factor_setup.view_box} style="background:white">
          <path fill="black" d={auth.two_factor_setup.qr_path} />
        </svg>
        <p>Manual key <code>{auth.two_factor_setup.secret}</code></p>
        <form action={auth.confirm_two_factor}>
          <label>Code <input name="code" inputmode="numeric" autocomplete="one-time-code" required /></label>
          <button>Turn on 2FA</button>
        </form>
      {:else}
        <form action={auth.begin_two_factor}>
          <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
          <button>Set up authenticator</button>
        </form>
      {/if}
    {/if}
  {/if}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the first action
ctx.auth_mut().begin_two_factor(&current_password)?;

// In the account loader
let setup = ctx.auth().two_factor_setup()?;

// In the confirmation action
let recovery_codes = ctx.auth_mut().confirm_two_factor(&code)?;
```

The built-in form returns the codes only in the successful POST response. In custom Rust handlers, return the codes to the user once in a private response. Never put them in a URL, log or success notice.

## Replace codes or disable 2FA

Both actions require the current password and a fresh authenticator code or unused recovery code. Show these forms only to enrolled users. Put the replacement form on the page that renders `auth.recovery_codes`.

**Client**

```zidren
<form action={auth.regenerate_recovery_codes}>
  <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
  <label>Code <input name="code" autocomplete="one-time-code" required /></label>
  <button>Replace recovery codes</button>
</form>
{#each auth.recovery_codes as code}
  <p><code>{code}</code></p>
{/each}
<form action={auth.disable_two_factor}>
  <label>Password <input type="password" name="current_password" autocomplete="current-password" required /></label>
  <label>Code <input name="code" autocomplete="one-time-code" required /></label>
  <button>Turn off 2FA</button>
</form>
```

**Server**

```rust
// In the replacement action
let codes = ctx.auth_mut().regenerate_recovery_codes(&current_password, &code)?;

// In the disable action
ctx.auth_mut().disable_two_factor(&current_password, &code)?;
```

Replacing codes invalidates the previous set. Enabling or disabling 2FA and replacing recovery codes all rotate the current session, end other sessions and invalidate outstanding email codes. There is no email-only bypass if the user loses both the authenticator and all recovery codes.
