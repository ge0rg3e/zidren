# Passkeys

Let users sign in with their device's screen lock or a compatible security key. Zidren requests a discoverable WebAuthn credential with user verification. The browser asks the user to choose a key, so the sign-in form can skip both email and password. If the account uses [two-factor authentication](/docs/authentication/two-factor.md), the user still needs a fresh authenticator code or an unused recovery code.

## Try it locally

Run `zidren dev` in `examples/auth` and open `http://localhost:3007` using the port shown by your server. Use the same hostname throughout. The numerical loopback address does not enable passkeys.

1. Create a password account. Select **Manage passkeys** and give the key a name.
2. Enter the current password and, if enabled, your second factor. Choose **Add passkey** and follow the device prompt.
3. Sign out. Select **Continue with a passkey** and choose the credential you just created. If your account has 2FA, expand the code field first.

Use a hybrid or client page in a browser with WebAuthn JSON support. The Zidren runtime calls the browser credential API for you. Keep password sign-in available for unsupported browsers and devices.

## Test on a phone

Open the app on a hostname that the phone can resolve, with an HTTPS certificate the phone trusts. Set `ZIDREN_PASSKEY_ORIGIN` to that exact origin. A local IP address can serve the page, but WebAuthn requires a domain. On a phone, `localhost` points to the phone itself unless you forward the development port over USB.

Sign in with your password on the test domain and add a passkey there. A key registered on `localhost` belongs to that relying party and cannot sign you in on a different domain.

## Configure the server

Development on loopback uses `http://localhost:<port>` by default. In production, set the exact public origin and run the new binary's `migrate` command before serving requests.

```sh
ZIDREN_HTTPS=1
ZIDREN_PASSKEY_ORIGIN=https://accounts.example.com
```

Terminate HTTPS at your trusted proxy and preserve the public Host header. Include any nonstandard port. Omit paths, queries and fragments. The hostname becomes the relying party ID. Keep it stable across deployments. Production leaves enrollment and passkey sign-in disabled when the origin is unset.

## Sign in

Place this form alongside your existing email sign-in. The code field is optional for users without 2FA. Use a text input so it also accepts recovery codes.

**Client**

```zidren
{#if !auth.signed_in && auth.passkeys_available}
  <form action={auth.sign_in_passkey}>
    {#if auth.two_factor_available}
      <label>2FA code if enabled
        <input name="code" autocomplete="one-time-code" />
      </label>
    {/if}
    <button>Continue with a passkey</button>
  </form>
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// First request. Send the public options to the browser.
let options = ctx.auth_mut().begin_passkey_sign_in()?;

// Second request. Verify the browser credential and optional 2FA code.
ctx.auth_mut().finish_passkey_sign_in(&credential, &code)?;
```

## Add a passkey

Only signed-in password accounts can enroll. Choose a name up to 64 characters long. Each account can register up to ten keys. Zidren checks the password and any required second factor before the device prompt. A recovery code is consumed at this step even if the user later cancels.

**Client**

```zidren
{#if auth.signed_in && auth.passkeys_available}
  {#if auth.session.has_password}
    <form action={auth.register_passkey}>
      <label>Passkey name <input name="name" maxlength="64" required /></label>
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Add passkey</button>
    </form>
  {/if}
{/if}
{#if form.error != ""}<p role="alert">{form.error}</p>{/if}
```

**Server**

```rust
// First request. Use an empty code for accounts without 2FA.
let options = ctx.auth_mut().begin_passkey_registration(&password, &name, &code)?;

// Second request. Store the verified public credential.
ctx.auth_mut().finish_passkey_registration(&credential)?;
```

The built-in forms handle both requests. For custom Rust handlers, return the public options from the first request. Pass the browser credential as a JSON string on the second request. Keep both requests on the same origin and session with CSRF protection. A challenge expires in two minutes, is single-use and replaces the previous challenge for that session.

## List and remove keys

Use the public record ID to remove one passkey. The user can also delete the saved entry from their device or password manager.

**Client**

```zidren
{#if auth.signed_in}
  {#each auth.passkeys as key (key.id)}
    <p>{key.name} · Added {key.created_at} UTC</p>
    <form action={auth.remove_passkey}>
      <input type="hidden" name="id" value={key.id} />
      <label>Current password
        <input type="password" name="current_password" autocomplete="current-password" required />
      </label>
      {#if auth.session.two_factor_enabled}
        <label>Authenticator or recovery code
          <input name="code" autocomplete="one-time-code" required />
        </label>
      {/if}
      <button>Remove passkey</button>
    </form>
  {/each}
{/if}
```

**Server**

```rust
let keys = ctx.auth().list_passkeys()?;
ctx.auth_mut().remove_passkey(&id, &password, &code)?;
```

Adding or removing a passkey rotates the current session, ends other sessions and invalidates outstanding email codes. Changing a known password keeps the keys. [Resetting a forgotten password](/docs/sessions.md#reset-a-forgotten-password) revokes all passkeys and sessions while keeping 2FA enabled.

## Troubleshooting

- **The button is missing.** The sign-in example shows it only when signed out and `auth.passkeys_available` is true. Check the hostname, scheme and port against the configured origin. For local development, open `localhost` instead of `127.0.0.1`.
- **Passkey request cancelled or unavailable.** The browser could not complete the device prompt. Check that the device has a screen lock and that the browser can use a passkey provider. A working fingerprint reader alone does not guarantee browser support. Try a compatible security key or sign in with your password.
- **Could not verify this passkey.** Start again in the same tab. Challenges expire after two minutes. Starting another request in the same session replaces the first challenge.
