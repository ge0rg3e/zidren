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

> Match the callback origin to `ZIDREN_AUTH_URL`, including the port. Use HTTPS in production.

## 2. Configure Zidren

Load credentials from server secrets, then restart.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="dropbox"
ZIDREN_DROPBOX_CLIENT_ID="$DROPBOX_CLIENT_ID"
ZIDREN_DROPBOX_CLIENT_SECRET="$DROPBOX_CLIENT_SECRET"
```

To keep other providers enabled, add `dropbox` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `account_info.read`.

## Sign in with Dropbox

Open Studio and choose **Continue with Dropbox**.

Show the button only when the provider appears in `auth.providers`.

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

Zidren calls `users/get_current_account` to read the account ID and verified email. The Dropbox app key identifies the application. After sign-in, [read the session](/docs/authentication.md#read-the-session) at `/`.

## Insufficient permissions

Check that `account_info.read` is enabled and authorize the app again after changing permissions. A manually generated access token cannot replace the app key and secret.

If the email already belongs to another account, sign in with the original method. See [Dropbox OAuth guide](https://developers.dropbox.com/oauth-guide) for the provider settings.
