# Custom OIDC

Connect a trusted identity service that publishes OpenID Connect discovery metadata. The alias `work` in this guide gives your application a **Company account** sign-in button.

## 1. Register a web client

In your identity service, create a confidential web client with the authorization code flow. Enable PKCE with S256 and permit `openid`, `profile` and `email`. Register this callback on your public HTTPS origin.

```text
https://app.example.com/_zidren/auth/work/callback
```

Choose a unique alias of up to 40 lowercase letters, digits or underscores. The alias becomes the callback segment and the credential prefix. Use the same alias throughout the setup.

> **Identity stability** The alias and issuer together identify the provider. Changing either affects how existing accounts are matched. Keep them stable after launch.

## 2. Check discovery

Open the issuer's [discovery document](https://openid.net/specs/openid-connect-discovery-1_0.html). For this example the document is at `https://login.example.org/realms/company/.well-known/openid-configuration`.

- The `issuer` value must match the configured issuer exactly.
- Authorization, token and UserInfo endpoints must use HTTPS on the issuer's origin, without embedded credentials, query strings or fragments.
- The provider must advertise `S256` in `code_challenge_methods_supported` and accept client secret POST or Basic authentication.
- UserInfo must return a stable string `sub`, an email and boolean `email_verified: true`.

## 3. Configure Zidren

Replace both example domains and supply the credentials through the server environment. Use the issuer URL itself for `ZIDREN_WORK_ISSUER`. Preserve the public Host header through your HTTPS proxy.

```powershell
$env:ZIDREN_HTTPS = "1"
$env:ZIDREN_AUTH_URL = "https://app.example.com"
$env:ZIDREN_AUTH_PROVIDERS = "oidc:work"
$env:ZIDREN_WORK_NAME = "Company account"
$env:ZIDREN_WORK_ISSUER = "https://login.example.org/realms/company"
$env:ZIDREN_WORK_CLIENT_ID = $env:WORK_CLIENT_ID
$env:ZIDREN_WORK_CLIENT_SECRET = $env:WORK_CLIENT_SECRET
```

Restart the server. For two issuers, use distinct aliases such as `oidc:work,oidc:partners` and configure both prefixes separately.

## Sign in

Use the alias `work` in application code. The `oidc:` prefix belongs only in the environment variable.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/work`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "work"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    Ok(json!({"providers": ctx.auth().providers()}))
}
```

## Troubleshooting

If startup fails, check the exact issuer, its TLS certificate and the discovery fields above. Zidren rejects discovery redirects and endpoints on other origins. If sign-in fails after consent, check that the UserInfo service returns the required claims. Avoid logging tokens and callback query strings.
