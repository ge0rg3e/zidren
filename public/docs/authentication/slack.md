# Slack

Add Sign in with Slack using the OpenID Connect flow for workspace members.

## 1. Create your Slack application

Open [Slack app dashboard](https://api.slack.com/apps) and sign in with the account that will manage the application.

1. Select or create a Slack app in a workspace you can use for testing.
2. In **OAuth & Permissions**, add the HTTPS callback to **Redirect URLs** and save the list.
3. Open **Basic Information** and copy the client ID and client secret from **App Credentials**.

**Callback URL**

```text
https://app.example.com/_zidren/auth/slack/callback
```

> **Use HTTPS** Replace `app.example.com` with the public HTTPS host of your deployment or development proxy. Forward the public Host header to Zidren.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_HTTPS = "1"
$env:ZIDREN_AUTH_URL = "https://app.example.com"
$env:ZIDREN_AUTH_PROVIDERS = "slack"
$env:ZIDREN_SLACK_CLIENT_ID = $env:SLACK_CLIENT_ID
$env:ZIDREN_SLACK_CLIENT_SECRET = $env:SLACK_CLIENT_SECRET
```

To keep other providers enabled, add `slack` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with Slack

Open Studio and choose **Continue with Slack**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/slack`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "slack"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "slack");
    Ok(json!({"provider": provider}))
}
```

Zidren uses the Slack OpenID authorization and token endpoints. The server calls `openid.connect.userInfo` to read the verified account email. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Scope or redirect error

Keep Sign in with Slack scopes separate from permissions for bot installation. Check the HTTPS redirect URL, including its path, and confirm the workspace allows the application.

If the email already belongs to another account, sign in with the original method. See [Sign in with Slack setup](https://docs.slack.dev/authentication/sign-in-with-slack/) for the provider settings.
