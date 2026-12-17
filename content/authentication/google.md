# Google

Use a Google web application to sign people in with their verified account email.

## 1. Create your Google application

Open [Google Cloud](https://console.cloud.google.com/auth/clients) and sign in with the account that will manage the application.

1. Choose a project. In **Google Auth Platform**, complete the branding and audience settings. If the application is in testing, add the accounts that will try it.
2. Open **Clients** and create a client of type **Web application**.
3. Under **Authorized redirect URIs**, register the exact callback below. Save the client ID and client secret in your server environment.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/google/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/google/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_AUTH_URL = "http://127.0.0.1:3000"
$env:ZIDREN_AUTH_PROVIDERS = "google"
$env:ZIDREN_GOOGLE_CLIENT_ID = $env:GOOGLE_CLIENT_ID
$env:ZIDREN_GOOGLE_CLIENT_SECRET = $env:GOOGLE_CLIENT_SECRET
```

To keep other providers enabled, add `google` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with Google

Open Studio and choose **Continue with Google**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/google`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "google"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "google");
    Ok(json!({"provider": provider}))
}
```

Zidren reads the Google subject, email and email verification status from UserInfo. The browser only needs to start the redirect. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Redirect URI mismatch

Compare the redirect URI in Google Cloud with the public origin and the exact callback path. An authorized JavaScript origin is a separate setting. For a test account that cannot open the consent screen, check the selected audience and the test user list.

If the email already belongs to another account, sign in with the original method. See [Google OAuth setup](https://developers.google.com/identity/protocols/oauth2/web-server) for the provider settings.
