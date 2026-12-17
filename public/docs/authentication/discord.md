# Discord

Use Discord OAuth2 to identify a user and read the verification status of their email.

## 1. Create your Discord application

Open [Discord Developer Portal](https://discord.com/developers/applications) and sign in with the account that will manage the application.

1. Create an application or select the application you want people to see on the consent screen.
2. Open **OAuth2**, add the callback under **Redirects** and save the change.
3. Copy the client ID and client secret from the OAuth2 settings. Keep the bot token separate.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/discord/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/discord/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_AUTH_URL = "http://127.0.0.1:3000"
$env:ZIDREN_AUTH_PROVIDERS = "discord"
$env:ZIDREN_DISCORD_CLIENT_ID = $env:DISCORD_CLIENT_ID
$env:ZIDREN_DISCORD_CLIENT_SECRET = $env:DISCORD_CLIENT_SECRET
```

To keep other providers enabled, add `discord` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `identify email`.

## Sign in with Discord

Open Studio and choose **Continue with Discord**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/discord`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "discord"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "discord");
    Ok(json!({"provider": provider}))
}
```

The `identify` scope supplies the Discord user ID. The `email` scope supplies the email address and its verification flag. A bot invitation is unnecessary. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Email is unavailable

Confirm the user verified the email on their Discord account. If the wrong screen opens, start from the Zidren sign-in link and check the OAuth2 redirect list.

If the email already belongs to another account, sign in with the original method. See [Discord OAuth2 guide](https://docs.discord.com/developers/topics/oauth2) for the provider settings.
