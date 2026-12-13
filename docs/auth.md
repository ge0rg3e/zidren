# Authentication in Rust

Zidren uses the same session for page loaders, form actions, JSON handlers and the Rust browser client. Start with `zidren new demo --template studio` or use an app with a Rust handler. Run the new binary's `migrate` command before serving an existing production database. Development applies the authentication tables automatically.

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

A session contains `user.id`, `user.email`, `email_verified` and `guest`. Anonymous requests return `None`. Use `ctx.require_user()?` to protect private routes. Scope database queries by that user's ID and check verification or guest status where your application requires it.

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

## Enable social sign-in

Choose providers in the server environment. Studio renders a button for each selection in the order given. Restart the server after changing the environment. Unlisted providers stay disabled even when credentials are present.

```powershell
$env:ZIDREN_AUTH_URL = "http://127.0.0.1:3000"
$env:ZIDREN_AUTH_PROVIDERS = "github,google"
$env:ZIDREN_GITHUB_CLIENT_ID = $env:GITHUB_CLIENT_ID
$env:ZIDREN_GITHUB_CLIENT_SECRET = $env:GITHUB_CLIENT_SECRET
$env:ZIDREN_GOOGLE_CLIENT_ID = $env:GOOGLE_CLIENT_ID
$env:ZIDREN_GOOGLE_CLIENT_SECRET = $env:GOOGLE_CLIENT_SECRET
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

```powershell
$env:ZIDREN_AUTH_PROVIDERS = "google,oidc:work"
$env:ZIDREN_WORK_NAME = "Company account"
$env:ZIDREN_WORK_ISSUER = "https://login.example.org/realms/company"
$env:ZIDREN_WORK_CLIENT_ID = $env:WORK_CLIENT_ID
$env:ZIDREN_WORK_CLIENT_SECRET = $env:WORK_CLIENT_SECRET
```

Only configure issuers trusted by your application. At startup Zidren reads the issuer's discovery document and requires an exact issuer match, S256 support and same-origin HTTPS authorization, token and UserInfo endpoints. The token endpoint must accept client secret POST or Basic authentication. The UserInfo response must include a string `sub`, an email and boolean `email_verified: true`. The identity namespace includes the alias and issuer. Renaming either changes that identity namespace.

## Rust client

Set `ZIDREN_AUTH_API` on the server to expose the first-party JSON API. It is disabled by default. This setting is independent of form actions and the provider list.

| Value | Available client operations |
| --- | --- |
| `session` | Read the session, list social providers, sign out |
| `email` | Also sign in with email and password |
| `email,register` | Also allow public email registration |

Only enable public registration when it fits your app. These endpoints use the built-in authentication rules directly. Custom form checks, invitation requirements and onboarding actions do not run for JSON requests. Enabling a social provider also permits new social accounts.

Add the [client crate](../crates/zidren-auth-client) from your local checkout to a Rust client project.

```toml
[dependencies]
zidren-auth-client = { path = "../zidren/crates/zidren-auth-client" }
```

Use a Tokio runtime for native clients. Keep one client instance per user so the cookie jar follows that user's session.

```rust
use zidren_auth_client::{AuthClient, Error};

async fn login(email: &str, password: &str) -> Result<(), Error> {
    let mut auth = AuthClient::new("http://127.0.0.1:3000")?;
    let session = auth.sign_in_email(email, password).await?;
    assert_eq!(auth.get_session().await?, Some(session));
    auth.sign_out().await?;
    Ok(())
}
```

Use `auth.sign_up_email(email, password).await?` to register. Handle `Error::Rejected { status, message }` for server validation errors. The client obtains a CSRF token automatically. After an expired session, read the session again before retrying a user operation.

For a Rust application targeting `wasm32-unknown-unknown`, initialize the client in the browser.

```rust
let mut auth = zidren_auth_client::AuthClient::browser()?;
let providers = auth.providers().await?;
auth.sign_in_social("github").await?;
```

The browser client uses the page's origin and HTTP-only cookie. Social sign-in leaves the page. Read the session again after the redirect. In a native app, `auth.social_url("github").await?` returns a URL that signs in the browser opening it. The native cookie jar remains separate. The WebAssembly client is a Rust library for a separate frontend build. A standard Studio page uses Zidren form actions and links directly.

## Deployment and tests

Use `ZIDREN_HTTPS=1` behind a trusted TLS proxy, set `ZIDREN_AUTH_URL` to your public HTTPS origin and preserve its Host header. Restrict direct access to the application port. Redact callback query strings, cookies, CSRF headers and request bodies from logs. Apply request limits at the edge for authentication endpoints. Keep the SQLite database on persistent private storage.

Build Studio, then run these checks from the repository root.

```sh
python tests/oauth.py
cargo test --release --locked --workspace --test studio -- --ignored
cargo test --release --locked -p zidren-actions oauth
cargo check --release --locked -p zidren-auth-client --target wasm32-unknown-unknown
```

These checks use disposable databases and simulated provider responses. Before launch, exercise each actual provider with your registered callback, including denied consent and accounts with a missing or unverified email.
