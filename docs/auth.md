# Authentication

Use the built-in `auth` binding in a page, layout or component. Zidren includes the backend automatically. Development applies local SQLite migrations on startup. For [remote identities](orm.md#unified-storage), run `zidren db migrate` before starting the server. If you add the first backend feature to a running frontend-only project, restart `zidren dev`. In production, run the new binary's `migrate` command before serving requests.

## Email auth on HTTP routes

Zidren detects email forms automatically on Cloudflare Workers and Vercel. Apps with async `HttpContext` routes use the same flow in `zidren dev` and Docker. Native database apps retain server-rendered auth. For [Neon SQL](serverless/README.md#portable-neon-queries), run `zidren db auth-schema` and apply the printed PostgreSQL schema in the Neon SQL Editor. Set `ZIDREN_DATABASE_URL` at runtime. Set `ZIDREN_HTTPS=1` when serving the native app or Docker behind HTTPS.

Use the same actions in your pages on every target. Zidren handles submission, CSRF, errors and same-origin redirects.

```zidren
<form action={auth.sign_in_email} data-redirect="/dashboard/">
  <input type="email" name="email" autocomplete="username" required />
  <input type="password" name="password" autocomplete="current-password" required />
  <button>Sign in</button>
  <p role="alert"></p>
</form>
```

Registration uses `auth.sign_up_email` with the same fields and a password of at least 12 characters. Use `auth.sign_out` on a form with a submit button. Zidren generates the matching POST routes under `/api/auth/` for `register`, `login` and `logout`. Only actions used by a page, layout or reachable component get a route. GET `/api/auth/session` returns `signed_in` and a user object with `id` and `email`, or a null user. Sessions expire after seven days.

Rendered HTML is public. In each private Rust HTTP handler, call `let user = ctx.require_user().await?;` and scope every query to `user.id`. See [Pinboard](../examples/cloudflare-neon) for a working example.

HTTP auth covers email and password sessions. The native features below, including server-rendered account data, passkeys and two-factor challenges, require the native database runtime. HTTP login rejects accounts with two-factor authentication enabled.

## Built-in client

Place this in `app/routes/page.zidren`. No imports, packages or `server.rs` are required. Run the [accounts demo](../examples/auth) to try it with registration and social buttons.

```zidren
{#if auth.signed_in}
  <p>{auth.session.user.email}</p>
  <form action={auth.sign_out}><button>Sign out</button></form>
{:else}
  <form action={auth.sign_in_email}>
    <label>Email <input type="email" name="email" autocomplete="username" required /></label>
    <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
    <button>Sign in</button>
  </form>
  {#each auth.providers as provider}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/each}
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

Zidren submits the form to the current page with a CSRF token. Hybrid and client pages update in place. Native submissions use a redirect after success. Read `auth.session` only when `auth.signed_in` is true. Session data comes from the current request and is refreshed after navigation or a form action.

For public registration, use [a signup form](../examples/auth/app/routes/register/page.zidren) with `action={auth.sign_up_email}` and the same field names. Every page that includes the form accepts registration, even inside a conditional, layout or component. For invitation-only signup, use a custom action that verifies the invitation on the server before creating an account. Always enforce access to private data in Rust.

## Server API

Read the current session from the request in any loader or JSON handler. Zidren resolves the session cookie before calling your handler.

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let session = ctx.auth().get_session()?;
    Ok(json!({
        "signed_in": session.is_some(),
        "providers": ctx.auth().providers()
    }))
}
```

A session contains `user.id`, `user.email`, `email_verified`, `guest` and `has_password`. Anonymous requests return `None`. Use `ctx.require_user()?` to protect private routes. Scope database queries by that user's ID and check verification or guest status where your application requires it.

In a form action with `&mut Context`, call one of the following methods. Studio uses these in [its sign-in handler](../examples/studio/app/routes/server.rs).

```rust
match name {
    "register" => ctx.auth_mut().sign_up_email(&email, &password),
    "login" => ctx.auth_mut().sign_in_email(&email, &password),
    "logout" => ctx.auth_mut().sign_out(),
    _ => Err(zidren_actions::Error::NotFound),
}
```

Registration signs the new account in immediately. Signing in and registering require an anonymous session. See [email verification and password recovery](full-stack.md#email-and-recovery) for verification codes and mail setup.

## Organizations and teams

Use [organizations and teams](organizations.md) to switch workspaces, invite members by email and manage roles. Protect custom writes with `ctx.with_organization` so a stale form cannot write to a different organization.

## Passkeys

Run `zidren dev` in [examples/auth](../examples/auth) and open `http://localhost:3007`. Use the port printed by your server. Keep the hostname as `localhost` throughout. Register a password account, open **Manage passkeys**, name your key and follow the device prompt. Sign out and choose **Continue with a passkey**. Enter a second factor first if the account has 2FA enabled.

On hybrid and client pages, the Zidren runtime handles the browser prompt and both POST requests. Keep password sign-in available for browsers without the WebAuthn JSON methods. Guest and social-only accounts cannot enroll.

For mobile testing, use a hostname the phone can resolve and an HTTPS certificate it trusts. A numeric LAN address cannot serve as the WebAuthn relying party ID. Register a separate key when switching from `localhost` to another domain.

If the button is missing, check `auth.passkeys_available` and the configured origin. If the browser reports “Passkey request cancelled or unavailable”, check the screen lock and passkey provider. A fingerprint reader can unlock the device even when the browser cannot use it for WebAuthn. Offer password sign-in as a fallback and keep any required second factor.

```zidren
{#if !auth.signed_in && auth.passkeys_available}
  <form action={auth.sign_in_passkey}>
    {#if auth.two_factor_available}
      <label>2FA code if enabled <input name="code" autocomplete="one-time-code" /></label>
    {/if}
    <button>Continue with a passkey</button>
  </form>
{/if}
```

See the [management page](../examples/auth/app/routes/passkeys/page.zidren) for enrollment and removal. `auth.passkeys` and `ctx.auth().list_passkeys()?` expose only the current user's public record IDs, names and creation dates. Each account can have ten passkeys.

| Form action | Input fields | Rust methods on `ctx.auth_mut()` |
| --- | --- | --- |
| `auth.register_passkey` | `name`, `current_password`, `code` | `begin_passkey_registration(password, name, code)?`, then `finish_passkey_registration(credential)?` |
| `auth.sign_in_passkey` | `code` | `begin_passkey_sign_in()?`, then `finish_passkey_sign_in(credential, code)?` |
| `auth.remove_passkey` | `id`, `current_password`, `code` | `remove_passkey(id, password, code)?` |

Use an empty string for `code` when 2FA is off. Enrollment checks the password and second factor before the device prompt. A recovery code is consumed even if the prompt is cancelled. Custom Rust handlers should return the public options from the first request and pass the JSON credential string from the browser to the second. Both requests require the same session, origin and CSRF protection. Each challenge expires in two minutes and replaces any previous challenge in that session.

Adding or removing a key rotates the current session, ends other sessions and invalidates outstanding email codes. A forgotten-password reset revokes all passkeys and preserves 2FA. Changing a known password keeps passkeys. Removing a key on the server leaves the saved entry in the user's password manager.

In production, run the new binary's `migrate` command, set `ZIDREN_HTTPS=1` and configure `ZIDREN_PASSKEY_ORIGIN=https://accounts.example.com` with your exact external origin. Preserve the Host header behind your trusted HTTPS proxy. The hostname becomes the relying party ID. Changing it breaks existing credentials. Production leaves passkey sign-in and enrollment disabled without this setting.

## Two-factor authentication

Run `zidren dev` in [examples/auth](../examples/auth). Create a password account and open **Two-factor authentication**. Enter the current password, scan the QR code in an authenticator app and confirm a six-digit code. Save the eight recovery codes immediately. Wait for a new code before signing in again.

With local SQLite on loopback, development generates an encryption key in `.zidren/2fa.key` when the app declares `auth.begin_two_factor`. Keep that file private and out of version control. In production or with remote identity storage, store 32 random bytes as 64 lowercase hex characters in the server secret `ZIDREN_2FA_KEY`. Use the same key on every instance and across restarts. Back it up separately from the database. Run the new binary's `migrate` command before serving requests. Without a configured key, production leaves setup disabled on a fresh database and refuses startup if enrolled accounts already exist.

Update all sign-in forms before enabling enrollment. The built-in `auth.sign_in_email` form and optional JSON sign-in endpoint accept a `code` field alongside `email` and `password`. Use a text input so the field also accepts recovery codes. Password-only calls cannot sign in an enrolled account. The Rust equivalent is `ctx.auth_mut().sign_in_email_with_code(&email, &password, &code)?`.

The [setup page](../examples/auth/app/routes/two-factor/page.zidren) shows the complete flow. Offer it when `auth.two_factor_available` is true and the signed-in user has `auth.session.has_password`. Read `auth.session.two_factor_enabled` for current enrollment.

| Form action | Input fields | Rust method on `ctx.auth_mut()` |
| --- | --- | --- |
| `auth.begin_two_factor` | `current_password` | `begin_two_factor(password)?` |
| `auth.confirm_two_factor` | `code` | `confirm_two_factor(code)?` |
| `auth.regenerate_recovery_codes` | `current_password`, `code` | `regenerate_recovery_codes(password, code)?` |
| `auth.disable_two_factor` | `current_password`, `code` | `disable_two_factor(password, code)?` |

Setup expires after ten minutes and belongs to the requesting session. On a route declaring the confirmation form, `auth.two_factor_setup.pending` indicates when to display `secret`, `view_box` and `qr_path`. Custom loaders can use `ctx.auth().two_factor_setup()?`. QR generation is local. Keep third-party scripts and recording tools off this page.

Confirmation and replacement return the recovery codes once. Render `auth.recovery_codes` on the same page as the form. Custom Rust actions receive the codes directly and must show them privately. Changing the factor or replacing codes rotates the session, ends other sessions and revokes outstanding email codes. Password reset leaves 2FA enabled. Users need an authenticator or an unused recovery code to get back in.

## Manage active sessions

Create `app/routes/sessions/page.zidren`. Test with two browser profiles. Tabs sharing a cookie count as one session.

See the [accounts demo](../examples/auth/app/routes/sessions/page.zidren).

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

The Rust API exposes the same operations in handlers.

```rust
// In a loader
let sessions = ctx.auth().list_sessions()?;

// In a single-session action, read id from the form
ctx.auth_mut().revoke_session(&id)?;

// In a separate action, keep only the current session
let revoked = ctx.auth_mut().revoke_other_sessions()?;
```

Current session first. Entries include public `id`, `current`, `device` and UTC `signed_in_at` and `expires_at`. Device labels are estimates for display only. Signed-out users see an empty list.

Revocation takes effect on the next request. Invalid, unrelated and current IDs share one error. Use `auth.sign_out` for the current session.

Run the new executable's `migrate` command before serving an existing production database. Sessions created before migration appear as **Unknown device**. Development applies local SQLite migrations automatically. Run `zidren db migrate` for remote storage.

## Change a password

The [accounts demo](../examples/auth/app/routes/password/page.zidren) shows a change form only when the user is signed in and `auth.session.has_password` is true. Guest and social-only accounts cannot set a password this way.

```zidren
<form action={auth.change_password}>
  <label>Current password <input type="password" name="current_password" autocomplete="current-password" required /></label>
  <label>New password <input type="password" name="new_password" autocomplete="new-password" required /></label>
  <button>Change password</button>
</form>
```

Add a `confirmation` field to check a second entry on the server. In a custom Rust action call `ctx.auth_mut().change_password(&current_password, &new_password)?`. The current password must match and the new password must be different, at least 12 characters and at most 512 bytes.

On success the current browser receives a new session and CSRF token. Zidren revokes the previous sessions and clears outstanding reset and verification codes in the same transaction. Use `form.success` and `form.error` for feedback.

## Verify email and reset passwords

The [verification component](../examples/auth/app/components/VerifyEmail.zidren) and [password recovery page](../examples/auth/app/routes/recover/page.zidren) use the built-in actions below. Each action can also be called directly from a custom Rust handler.

| Form action | Input names | Rust equivalent |
| --- | --- | --- |
| `auth.request_verification` | None | `ctx.auth_mut().request_verification()?` |
| `auth.verify_email` | `code` | `ctx.auth_mut().verify_email(&code)?` |
| `auth.request_password_reset` | `email` | `ctx.auth_mut().request_password_reset(&email)?` |
| `auth.reset_password` | `code`, `password`, optional `confirmation` | `ctx.auth_mut().reset_password(&code, &password)?` |

Use the verification forms for a signed-in password account and the reset forms for anonymous users. Read `auth.session.email_verified` inside the signed-in branch. Display `form.success` and `form.error` for feedback. The reset request gives the same confirmation for known and unknown addresses. A successful reset revokes the account's sessions and outstanding codes.

Use `auth.mail_enabled` to decide whether to offer email delivery and `auth.mail_preview` to show a development inbox hint. Run `zidren dev` in `examples/auth` and open the email flow. Run `zidren mail` in a second terminal in that directory. Use the latest code within 15 minutes. Keep codes out of URLs and logs. See [production mail settings](full-stack.md#email-and-recovery) for deployment.

## Enable social sign-in

Choose providers in the server environment. Studio renders a button for each selection in the order given. Restart the server after changing the environment. Unlisted providers stay disabled even when credentials are present.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000" \
ZIDREN_AUTH_PROVIDERS="github,google" \
ZIDREN_GITHUB_CLIENT_ID="$GITHUB_CLIENT_ID" \
ZIDREN_GITHUB_CLIENT_SECRET="$GITHUB_CLIENT_SECRET" \
ZIDREN_GOOGLE_CLIENT_ID="$GOOGLE_CLIENT_ID" \
ZIDREN_GOOGLE_CLIENT_SECRET="$GOOGLE_CLIENT_SECRET" \
zidren dev
```

Register the exact callback URL at each provider. For the example above, use `http://127.0.0.1:3000/_zidren/auth/github/callback` and `http://127.0.0.1:3000/_zidren/auth/google/callback`. Open the site at the same origin. A different host or port changes the callback. Some providers require an HTTPS development domain.

| Provider ID | Credential prefix | Requested scopes |
| --- | --- | --- |
| `github` | `ZIDREN_GITHUB` | `read:user user:email` |
| `google` | `ZIDREN_GOOGLE` | `openid profile email` |
| `discord` | `ZIDREN_DISCORD` | `identify email` |
| `gitlab` | `ZIDREN_GITLAB` | `openid profile email` |
| `linkedin` | `ZIDREN_LINKEDIN` | `openid profile email` |
| `slack` | `ZIDREN_SLACK` | `openid profile email` |
| `dropbox` | `ZIDREN_DROPBOX` | `account_info.read` |

Append `_CLIENT_ID` and `_CLIENT_SECRET` to the prefix. Store both in server environment variables. Keep secrets out of the source tree, HTML, client code and logs. A missing credential for an enabled provider stops startup.

In a custom sign-in page, return `providers` from the loader above and use ordinary links.

```zidren
{#each data.providers as provider}
  <a href={provider.url} data-reload>Continue with {provider.name}</a>
{/each}
```

The browser leaves the site for authorization and returns to `/_zidren/auth/{id}/callback`. Successful sign-in redirects to `/`. Zidren sends a PKCE S256 challenge, stores a one-use state bound to the current session and provider for ten minutes, and exchanges the code on the server. Starting another sign-in replaces the pending attempt. Provider enforcement of PKCE varies. See [OAuth security guidance](https://www.rfc-editor.org/rfc/rfc9700.html#section-2.1).

Zidren reads the profile with the access token obtained directly from the token endpoint. It requires a verified email and a stable provider subject. GitHub must report a verified primary email. Missing claims prevent sign-in. Zidren does not accept ID tokens submitted by clients or store provider access or refresh tokens. Social accounts have no password. A matching email on an existing account never links identities automatically. Use the original sign-in method in that case. A provider email change requires manual resolution.

## Additional identity providers

For a compatible provider with OpenID Connect discovery, add a named entry such as `oidc:work` to the list. Choose a unique lowercase alias using letters, digits and underscores. Register `/_zidren/auth/work/callback` on your site's public origin.

```sh
ZIDREN_AUTH_PROVIDERS="google,oidc:work"
ZIDREN_WORK_NAME="Company account"
ZIDREN_WORK_ISSUER="https://login.example.org/realms/company"
ZIDREN_WORK_CLIENT_ID="$WORK_CLIENT_ID"
ZIDREN_WORK_CLIENT_SECRET="$WORK_CLIENT_SECRET"
```

Only configure issuers trusted by your application. At startup Zidren reads the issuer's discovery document and requires an exact issuer match, S256 support and same-origin HTTPS authorization, token and UserInfo endpoints. The token endpoint must accept client secret POST or Basic authentication. The UserInfo response must include a string `sub`, an email and boolean `email_verified: true`. The identity namespace includes the alias and issuer. Renaming either changes that identity namespace.

## Optional JSON endpoints

Set `ZIDREN_AUTH_API` on the server to expose the first-party JSON API. It is disabled by default. This setting is independent of form actions and the provider list.

| Value | Available client operations |
| --- | --- |
| `session` | Read the session, list social providers, sign out |
| `email` | Also sign in with email and password |
| `email,register` | Also allow public email registration |

Only enable public registration when it fits your app. These endpoints use the built-in authentication rules directly. Custom form checks, invitation requirements and onboarding actions do not run for JSON requests. Enabling a social provider also permits new social accounts.

The `auth` binding works with the JSON endpoints disabled. If enabled, `GET /_zidren/auth/session` and `GET /_zidren/auth/providers` return the session or public provider list. Send the returned `X-Zidren-CSRF` header and the session cookie with JSON POST requests to `/_zidren/auth/sign-in/email`, `/_zidren/auth/sign-up/email` or `/_zidren/auth/sign-out`. Email requests accept `email` and `password`. Use the latest CSRF header after a session change.

## Deployment and tests

Use `ZIDREN_HTTPS=1` behind a trusted TLS proxy, set `ZIDREN_AUTH_URL` to your public HTTPS origin and preserve its Host header. Restrict direct access to the application port. Redact callback query strings, cookies, CSRF headers and request bodies from logs. Apply request limits at the edge for authentication endpoints. Keep the identity database on persistent private storage. See [unified storage](orm.md#unified-storage) to use PostgreSQL, MySQL or MariaDB for accounts and sessions.

Build the Studio and accounts examples with `zidren build` in each directory, then run these checks from the repository root.

```sh
python tests/oauth.py
python tests/auth.py
# After starting the accounts demo with zidren dev at least once
python tests/auth_recovery.py
python tests/sessions.py
python tests/password.py
python tests/password.py --release
python tests/two_factor.py
python tests/two_factor.py --release
python tests/passkeys.py
python tests/passkeys.py --release
python tests/organizations.py
python tests/organizations.py --release
python tests/invitations.py
python tests/invitations.py --release
python tests/ownership.py
cargo test --release --locked -p zidren-actions oauth
```

These checks use disposable databases and simulated provider responses. Before launch, exercise each actual provider with your registered callback, including denied consent and accounts with a missing or unverified email.
