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

> **Match the origin** The example uses Studio on port 3000. If you run on port 3002, change the port here and in `ZIDREN_AUTH_URL`. For production, register `https://app.example.com/_zidren/auth/github/callback` with your own host.

For separate preview and production domains, give each environment its own matching origin and OAuth app. A successful sign-in redirect should include your intended origin followed by `/_zidren/auth/github/callback` in the `redirect_uri` parameter. On [Vercel](/docs/serverless/vercel.md#database-and-github-sign-in), check the variables in the target environment and redeploy after changing them.

## 2. Configure Zidren

Set the following variables in the server process. The two values on the right must already be available from your secret manager. Restart the server after changing them.

```sh
ZIDREN_AUTH_URL="http://127.0.0.1:3000"
ZIDREN_AUTH_PROVIDERS="github"
ZIDREN_GITHUB_CLIENT_ID="$GITHUB_CLIENT_ID"
ZIDREN_GITHUB_CLIENT_SECRET="$GITHUB_CLIENT_SECRET"
```

To keep other providers enabled, add `github` to the [comma-separated list](/docs/authentication.md#social-sign-in). Zidren requests `read:user user:email`.

## Sign in with GitHub

Open Studio and choose **Continue with GitHub**.

In a custom page, use `auth.providers` to show the button only when enabled. The Server tab shows how to select the same provider in a Rust loader.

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

Zidren requests the account profile and the [email list](https://docs.github.com/en/rest/users/emails). A private primary address can work if the user grants access to email addresses. After a successful callback, Zidren signs the browser in and redirects to `/`. [Read the session](/docs/authentication.md#read-the-session) on the destination page.

## Missing primary email

Check that the GitHub account has a verified primary email and that the grant includes `user:email`. Zidren ignores secondary addresses, even if they are verified.

If the email already belongs to another account, sign in with the original method. See [GitHub OAuth app setup](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/creating-an-oauth-app) for the provider settings.
