# Dropbox

Authenticate a Dropbox user with the account information permission. File access is unnecessary.

## 1. Create your Dropbox application

Open [Dropbox App Console](https://www.dropbox.com/developers/apps) and sign in with the account that will manage the application.

1. Create a scoped application or select an existing one. Choose a name people will recognize on the consent screen.
2. Under **Permissions**, enable `account_info.read` and save the change.
3. In **Settings**, register the callback under OAuth 2 redirect URIs. Copy the **App key** as the client ID and the **App secret** as the client secret.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/dropbox/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/dropbox/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_AUTH_URL = "http://127.0.0.1:3000"
$env:ZIDREN_AUTH_PROVIDERS = "dropbox"
$env:ZIDREN_DROPBOX_CLIENT_ID = $env:DROPBOX_CLIENT_ID
$env:ZIDREN_DROPBOX_CLIENT_SECRET = $env:DROPBOX_CLIENT_SECRET
```

To keep other providers enabled, add `dropbox` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `account_info.read`.

## Sign in with Dropbox

Open Studio and choose **Continue with Dropbox**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/dropbox`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "dropbox"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "dropbox");
    Ok(json!({"provider": provider}))
}
```

Zidren calls `users/get_current_account` to read the account ID and verified email. The Dropbox app key identifies the application. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Insufficient permissions

Check that `account_info.read` is enabled and authorize the app again after changing permissions. A manually generated access token cannot replace the app key and secret.

If the email already belongs to another account, sign in with the original method. See [Dropbox OAuth guide](https://developers.dropbox.com/oauth-guide) for the provider settings.
