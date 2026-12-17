# Sessions and recovery

## Start with Studio

```sh
zidren new dashboard --template studio
cd dashboard
zidren dev
```

Studio reads the session with `ctx.auth().get_session()?`. See [authentication](/docs/authentication.md) to enable social providers or [email and password](/docs/authentication/email-password.md) for registration. Scope every private query to the current identity. Check `ctx.is_guest()?` to identify a guest. Signing out of a guest workspace deletes the guest user and dependent records with cascading foreign keys. A new guest sign-in also removes expired guest accounts.

Passwords use Argon2id. Session tokens rotate at sign-in and sign-out. Login and registration share an eight-attempt limit per email address per five minutes. Password reset applies only to accounts with a password.

## Protect a page

Use this loader in a private page's `server.rs`. The user must have a session and a verified address. Check the same conditions in each action that changes protected data.

```rust
use zidren_actions::{Context, Data, Error, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let user = ctx.require_user()?;
    if ctx.is_guest()? || !ctx.email_verified()? {
        return Err(Error::Forbidden);
    }
    Ok(json!({"email": user.email}))
}
```

In the adjacent template, read `{data.email}`. A guest also has an identity, so `require_user()` alone accepts guest sessions. Use [Context](/docs/context.md) for the full list of account methods.

## Registration and sign-in

Registration signs the new account in immediately. Passwords must contain at least 12 characters and at most 512 bytes. Studio lets users work with tasks before verifying their address. Guest mode is available through **Try the live demo** without a password.

Session cookies use HttpOnly and SameSite=Lax. Anonymous sessions last one hour and authenticated sessions last seven days. [Configure HTTPS](/docs/configuration.md#environment-variables) behind a trusted proxy. Use separate browser profiles to verify that two accounts see only their own records.

## Manage active sessions

Place the following in a page such as `app/routes/sessions/page.zidren`. Open the same account in two separate browser profiles, then visit the page to see both sign-ins. Tabs sharing one cookie count as a single session.

**Client**

```zidren
{#if auth.signed_in}
  {#each auth.sessions as session (session.id)}
    <article>
      <strong>{session.device}</strong>
      <small>Signed in {session.signed_in_at} UTC</small>
      {#if session.current}
        <span>This session</span>
      {:else}
        <form action={auth.revoke_session}>
          <input type="hidden" name="id" value={session.id} />
          <button>End session</button>
        </form>
      {/if}
    </article>
  {/each}
  <form action={auth.revoke_other_sessions}>
    <button>End all other sessions</button>
  </form>
  {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

**Server**

```rust
// In a loader
let sessions = ctx.auth().list_sessions()?;

// In a single-session action, read id from the form
ctx.auth_mut().revoke_session(&id)?;

// In a separate action, keep only the current session
let revoked = ctx.auth_mut().revoke_other_sessions()?;
```

The current session comes first. Each entry has a public `id`, a `current` flag, a `device` label and UTC timestamps `signed_in_at` and `expires_at`. Device labels come from browser hints and can be inaccurate. Use them only for display. Signed-out visitors get an empty list.

Both actions keep the current session. Use `auth.sign_out` to end it. An expired, unknown, current or unrelated target returns the same validation error. A revoked session loses access on its next request. Already rendered pages may still show their previous content.

Run the new executable's `migrate` command before serving an existing production database. Sessions created before migration appear as **Unknown device**. Development applies local SQLite migrations automatically. For [remote identities](/docs/orm.md#unified-storage), run `zidren db migrate` before starting the server.

## Email and recovery

In Studio, create an account, choose **Verify email** and request a code. In another terminal, run `zidren mail examples/studio` from the framework repository root. Inside an app or its subdirectories, `zidren mail` uses the nearest `zidren.toml`. Copy the last code for your address and operation into the form. To try password recovery, sign out and choose **Forgot password?**.

Local development on loopback writes test messages under the app's `.zidren/mail/`. These files contain plaintext codes. Keep the directory private and out of version control. The CLI shows the last 15 minutes. A subsequent delivery removes expired previews.

The [account handler](https://github.com/zidren-lab/zidren/tree/main/examples/studio/app/routes/account/server.rs) uses `ctx.request_verification()` and `ctx.verify_email(code)` for a signed-in account. Call `ctx.email_verified()?` in any handler that requires verification. Studio allows unverified users to manage their own tasks.

Use `ctx.request_password_reset(email)` and `ctx.reset_password(code, password)` for recovery. Studio returns the same confirmation for registered and unknown addresses. Codes expire in 15 minutes. Issuing another code for the same purpose replaces the first. Resetting the password revokes all sessions, [passkeys](/docs/authentication/passkeys.md) and outstanding email codes for the account. Two-factor authentication stays enabled. Use `ctx.success(message)` to show `{form.success}` after a successful action.

## Verify an email address

In a signed-in account page, send a code to the current user's email address. After verification, the page receives the updated `auth.session.email_verified` value. Only use session fields inside the signed-in branch.

**Client**

```zidren
{#if auth.signed_in}
  {#if auth.session.email_verified}
    <p>Email verified</p>
  {:else}
    {#if auth.mail_enabled && !auth.session.guest}
      <form action={auth.request_verification}>
        <button>Send verification code</button>
      </form>
      <form action={auth.verify_email}>
        <label>Verification code <input name="code" autocomplete="one-time-code" required /></label>
        <button>Verify email</button>
      </form>
    {/if}
  {/if}
{/if}
{#if form.success != ""}<p role="status">{form.success}</p>{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// In the request action
ctx.auth_mut().request_verification()?;

// In the confirmation action
ctx.auth_mut().verify_email(&code)?;
```

## Reset a forgotten password

Use these forms on a public recovery page. The first action gives the same confirmation for known and unknown addresses. The second takes a code and a new password. Include a field named `confirmation` to check both password entries on the server. After a successful reset, sign in with the new password.

**Client**

```zidren
{#if !auth.signed_in && auth.mail_enabled}
  <form action={auth.request_password_reset}>
    <label>Email <input type="email" name="email" autocomplete="username" required /></label>
    <button>Send reset code</button>
  </form>
  <form action={auth.reset_password}>
    <label>Reset code <input name="code" autocomplete="one-time-code" required /></label>
    <label>New password <input type="password" name="password" autocomplete="new-password" required /></label>
    <button>Update password</button>
  </form>
  {#if auth.mail_preview}<p>Local inbox. Run <code>zidren mail</code> in the app directory.</p>{/if}
  {#if form.success != ""}<p role="status">{form.success}</p>{/if}
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

**Server**

```rust
// In the request action
ctx.auth_mut().request_password_reset(&email)?;

// In the confirmation action
ctx.auth_mut().reset_password(&code, &password)?;
```

Each built-in action accepts POST requests on pages that declare that form. Zidren checks the session and CSRF token. Use the Rust calls inside your own actions if you need custom responses. Keep codes and passwords out of URLs and logs.

## Production mail

See [Mail](/docs/mail.md) for custom templates, local previews, STARTTLS and sending application emails from jobs.

Production builds disable delivery by default. Configure `ZIDREN_SMTP_HOST`, `ZIDREN_SMTP_USER`, `ZIDREN_SMTP_PASSWORD` and `ZIDREN_MAIL_FROM` together for authenticated SMTP with implicit TLS on port 465. Use a bare sender address. For account emails, a bounded in-memory queue decouples delivery from the request. Queued mail is lost on shutdown and failed deliveries are logged without retries. Add upstream request limits and monitor delivery failures before deployment.
