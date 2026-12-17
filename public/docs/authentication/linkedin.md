# LinkedIn

Use the Sign In with LinkedIn using OpenID Connect product for member authentication.

## 1. Create your LinkedIn application

Open [LinkedIn Developer Portal](https://www.linkedin.com/developers/apps) and sign in with the account that will manage the application.

1. Select an app or create one and complete the organization details that LinkedIn requests.
2. Under **Products**, request **Sign In with LinkedIn using OpenID Connect**. Confirm that the product is available to the app.
3. Open **Auth**, add the callback to the authorized redirect URLs, and copy the client ID and client secret.

**Callback URL**

```text
https://app.example.com/_zidren/auth/linkedin/callback
```

> **Use HTTPS** Replace `app.example.com` with the public HTTPS host of your deployment or development proxy. Forward the public Host header to Zidren.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_HTTPS = "1"
$env:ZIDREN_AUTH_URL = "https://app.example.com"
$env:ZIDREN_AUTH_PROVIDERS = "linkedin"
$env:ZIDREN_LINKEDIN_CLIENT_ID = $env:LINKEDIN_CLIENT_ID
$env:ZIDREN_LINKEDIN_CLIENT_SECRET = $env:LINKEDIN_CLIENT_SECRET
```

To keep other providers enabled, add `linkedin` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with LinkedIn

Open Studio and choose **Continue with LinkedIn**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/linkedin`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "linkedin"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "linkedin");
    Ok(json!({"provider": provider}))
}
```

The integration reads the member subject, email and verification status from LinkedIn UserInfo. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Member email unavailable

LinkedIn can omit `email` or `email_verified`. Check access to the OpenID Connect product and the email scope. Offer a different sign-in method if the member profile lacks a verified address.

If the email already belongs to another account, sign in with the original method. See [LinkedIn sign-in requirements](https://learn.microsoft.com/en-us/linkedin/consumer/integrations/self-serve/sign-in-with-linkedin-v2) for the provider settings.
