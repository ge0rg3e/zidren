# GitHub

Sign in with a GitHub OAuth app. Zidren uses the numeric account ID and a verified primary email.

## 1. Create your GitHub application

Open [GitHub developer settings](https://github.com/settings/developers) and sign in with the account that will manage the application.

1. Choose **OAuth Apps** and create an OAuth app. Give it a name and enter the homepage URL of your Zidren app.
2. Enter the callback below in **Authorization callback URL** and register the application.
3. Copy the client ID and generate a client secret. Save the secret when GitHub displays it.

**Callback URL**

```text
http://127.0.0.1:3000/_zidren/auth/github/callback
```

> Match the callback origin to `ZIDREN_AUTH_URL`, including the port. Use HTTPS in production.

Use a separate OAuth app per origin. On [Vercel](/docs/serverless/vercel.md#database-and-github-sign-in), redeploy after changing environment variables.

## 2. Configure Zidren

Load credentials from server secrets, then restart.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="github"
ZIDREN_GITHUB_CLIENT_ID="$GITHUB_CLIENT_ID"
ZIDREN_GITHUB_CLIENT_SECRET="$GITHUB_CLIENT_SECRET"
```

To keep other providers enabled, add `github` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `read:user user:email`.

## Sign in with GitHub

Open Studio and choose **Continue with GitHub**.

Show the button only when the provider appears in `auth.providers`.

**GET** `/_zidren/auth/github`

**Client**

```zidren
{#each auth.providers as provider}
  {#if provider.id == "github"}
    <a href={provider.url} data-reload>Continue with {provider.name}</a>
  {/if}
{/each}
```

**Server**

```rust
use zidren_actions::{Context, Data, Result, json};

pub fn load(ctx: &Context) -> Result<Data> {
    let provider = ctx.auth().providers().iter()
        .find(|item| item.id == "github");
    Ok(json!({"provider": provider}))
}
```

Zidren requests the account profile and the [email list](https://docs.github.com/en/rest/users/emails). A private primary address can work if the user grants access to email addresses. After sign-in, [read the session](/docs/authentication.md#read-the-session) at `/`.

## Missing primary email

Check that the GitHub account has a verified primary email and that the grant includes `user:email`. Zidren ignores secondary addresses, even if they are verified.

If the email already belongs to another account, sign in with the original method. See [GitHub OAuth app setup](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app) for the provider settings.
