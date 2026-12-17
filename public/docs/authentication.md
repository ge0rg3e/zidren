# Authentication

Use `auth` directly in a page, layout or component. Zidren supplies the session, form actions and provider links. You can start with just a `.zidren` page and use the same session in Rust handlers.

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

Choose a provider for setup instructions, callback URLs and code examples. The order in `ZIDREN_AUTH_PROVIDERS` controls the order of the buttons.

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

For multiple providers, combine their IDs and supply both credentials for each one. The example below assumes you already set the variables in the GitHub and Google guides.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000" \
ZIDREN_AUTH_PROVIDERS="github,google" \
zidren dev
```

A missing credential stops startup. Remove an ID and restart the server to disable its routes. Credentials alone do not enable a provider. Set variables in the process environment or your deployment's secret manager. For local development, see [environment files](/docs/configuration.md#environment-variables).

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
