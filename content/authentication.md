# Authentication

Use `auth` directly in a page, layout or component. Zidren supplies the session, form actions and provider links. You can start with just a `.zidren` page and use the same session in Rust handlers.

## Email auth on serverless

Zidren 0.5.3 detects email forms on [Cloudflare Workers](/docs/serverless/cloudflare.md) and [Vercel](/docs/serverless/vercel.md). Apps with async `HttpContext` routes can use the same code locally and in Docker.

1. Run `zidren db auth-schema`. This prints SQL. Apply the output in the Neon SQL Editor as the schema owner.
2. Set `ZIDREN_DATABASE_URL` in the runtime environment. Give the app role access to the identity tables used by the app.
3. Add a form to a page, layout or component used by a page.

```zidren
<form action={auth.sign_up_email} data-redirect="/dashboard/">
  <input type="email" name="email" autocomplete="username" required />
  <input type="password" name="password" minlength="12" autocomplete="new-password" required />
  <button>Create account</button>
  <p role="alert"></p>
</form>
```

Use `auth.sign_in_email` with the same fields for sign-in and `auth.sign_out` on a form with a submit button for sign-out. Zidren generates the matching POST endpoints under `/api/auth/` and handles CSRF. Check the current session with `GET /api/auth/session`. Sessions expire after seven days.

Prerendered pages are public. Call `ctx.require_user().await?` in each private API handler and [filter records by user ID](/docs/serverless/cloudflare.md#dynamic-api-routes). Accounts with two-factor authentication enabled cannot sign in by password alone. Server-rendered session data, social sign-in and two-factor challenges require the native runtime.

## Start with Studio

```sh
zidren new dashboard --template studio
cd dashboard
zidren dev
```

Open `http://127.0.0.1:3000`. Try a guest workspace or [create an account with email and password](/docs/authentication/email-password.md). Studio shows social buttons as soon as you configure a provider and restart the server.

> **Deployment** For an existing deployment, run the new binary's `migrate` command before serving requests. Development applies local SQLite migrations automatically. For [remote identities](/docs/orm.md#unified-storage), run `zidren db migrate` before starting the server.

To try the account settings separately, run `zidren dev` in `examples/auth` from the framework checkout. Open [localhost:3007](http://localhost:3007/), register and request an email verification code. In another terminal, run `zidren mail examples/auth` from the checkout root to read the local message.

## Two-factor authentication

Password accounts can [pair an authenticator and generate recovery codes](/docs/authentication/two-factor.md). Read `auth.session.two_factor_enabled` inside the signed-in branch. Include a `code` field in the login form before offering enrollment.

## Passkeys

Use [passkeys](/docs/authentication/passkeys.md) to sign in with a device or security key. Zidren handles the browser prompt and verifies the response on the server. Existing 2FA requirements still apply.

## Organizations and teams

Use [organizations and teams](/docs/authentication/organizations.md) to switch workspaces, invite members by email and manage roles. Protect custom writes with `ctx.with_organization` so a stale form cannot write to a different organization.

## Social sign-in

`ZIDREN_AUTH_PROVIDERS` sets the enabled providers and button order.

| Provider | ID | Identity requirement |
| --- | --- | --- |
| [Discord](/docs/authentication/discord.md) | `discord` | Verified Discord email |
| [Dropbox](/docs/authentication/dropbox.md) | `dropbox` | Verified account email |
| [GitHub](/docs/authentication/github.md) | `github` | Verified primary email |
| [GitLab](/docs/authentication/gitlab.md) | `gitlab` | Public, verified email on GitLab.com |
| [Google](/docs/authentication/google.md) | `google` | Verified Google account email |
| [LinkedIn](/docs/authentication/linkedin.md) | `linkedin` | Email and verification claims |
| [Slack](/docs/authentication/slack.md) | `slack` | Verified email from Sign in with Slack |
| [Custom OIDC](/docs/authentication/oidc.md) | `oidc:work` | Compatible issuer and UserInfo claims |

Supply credentials for every listed provider.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000" \
ZIDREN_AUTH_PROVIDERS="github,google" \
zidren dev
```

Missing credentials stop startup. Store them in server secrets or local [environment files](/docs/configuration.md#environment-variables). Remove a provider ID and restart to disable it.

## Built-in client

Place this in `app/routes/page.zidren`. Run `zidren dev` to start the application. The compiler detects `auth` and includes the backend automatically. If this is the first use of authentication in a running frontend-only project, restart the dev server.

```zidren
{#if auth.signed_in}
  <p>Signed in as {auth.session.user.email}</p>
  <form action={auth.sign_out}><button>Sign out</button></form>
{:else}
  <form action={auth.sign_in_email}>
    <label>Email <input type="email" name="email" autocomplete="username" required /></label>
    <label>Password <input type="password" name="password" autocomplete="current-password" required /></label>
    <button>Sign in</button>
  </form>
  {#if form.error != ""}<p role="alert">{form.error}</p>{/if}
{/if}
```

This form signs in an existing user. To create accounts, see [email registration](/docs/authentication/email-password.md#sign-up). The built-in actions work without a separate handler. Use a [custom action](/docs/handlers.md) for additional business rules.

## Render sign-in buttons

Each item in `auth.providers` contains only `id`, `name` and `url`. Keep `data-reload` so the browser follows the provider redirect. Studio already includes provider buttons.

```zidren
{#each auth.providers as provider}
  <a href={provider.url} data-reload>
    Continue with {provider.name}
  </a>
{/each}
```

## Read the session

**Client**

```zidren
{#if auth.signed_in}
  <p>{auth.session.user.email}</p>
{/if}
```

**Server**

```rust
let session = ctx.auth().get_session()?;
```

Read `auth.session` inside the signed-in branch. A session has `user.id`, `user.email`, `email_verified`, `guest` and `has_password`. The server returns `None` for anonymous visitors. The page receives fresh session data after an action or navigation. [Protect private data on the server](/docs/sessions.md#protect-a-page) even if the UI hides it.

## Optional JSON endpoints

The built-in client and Rust handlers work with these endpoints disabled. Set `ZIDREN_AUTH_API` on the server only if you need JSON routes.

| Value | Available operations |
| --- | --- |
| Unset | JSON auth endpoints disabled |
| `session` | Read the session, list providers and sign out |
| `email` | Also allow email sign-in |
| `email,register` | Also allow public email registration |

JSON operations use the built-in rules directly. Keep public registration disabled if you require an invitation.

## Security and deployment

- Social sign-in can create new accounts. Zidren checks the provider subject and verified email. It never merges two accounts just because their emails match.
- A sign-in attempt expires after ten minutes. Starting another attempt replaces the pending one. Zidren sends a PKCE S256 challenge, exchanges the authorization code on the server and reads the provider profile. It does not accept ID tokens submitted by the client.
- In production, set `ZIDREN_HTTPS=1` and use your public HTTPS origin for `ZIDREN_AUTH_URL`. Preserve the public Host header through a trusted proxy. Restrict direct access to the application port.
- Keep secrets out of templates and logs. Redact callback query strings, cookies, CSRF headers and request bodies. Apply request limits at the edge and test the registered callback before launch.
