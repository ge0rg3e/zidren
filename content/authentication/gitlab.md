# GitLab

Connect GitLab.com using a confidential application and a verified public email address.

## 1. Create your GitLab application

Open [GitLab applications](https://gitlab.com/-/user_settings/applications) and sign in with the account that will manage the application.

1. Create a new application under your user settings and enter an application name.
2. Set the **Redirect URI** below and keep **Confidential** enabled for the server-side exchange.
3. Select `openid`, `profile` and `email`. Save the application, then copy its Application ID and secret.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/gitlab/callback
```

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/gitlab/callback` with your own host.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```powershell
$env:ZIDREN_AUTH_URL = "http://127.0.0.1:3000"
$env:ZIDREN_AUTH_PROVIDERS = "gitlab"
$env:ZIDREN_GITLAB_CLIENT_ID = $env:GITLAB_CLIENT_ID
$env:ZIDREN_GITLAB_CLIENT_SECRET = $env:GITLAB_CLIENT_SECRET
```

To keep other providers enabled, add `gitlab` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `openid profile email`.

## Sign in with GitLab

Open Studio and choose **Continue with GitLab**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

**GET** `/_zidren/auth/gitlab`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "gitlab"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "gitlab");
    Ok(json!({"provider": provider}))
}
```

GitLab.com returns the profile from its [UserInfo endpoint](https://docs.gitlab.com/integration/openid_connect_provider/). Use the Application ID as the client ID. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Missing email claims

GitLab needs the email scope and a public email on the profile to return the required claims. Check the visibility and verification of that address. For a self-managed instance, review [custom OIDC requirements](/docs/authentication/oidc.md).

If the email already belongs to another account, sign in with the original method. See [GitLab identity provider setup](https://docs.gitlab.com/integration/oauth_provider/) for the provider settings.
