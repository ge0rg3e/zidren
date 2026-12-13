use serde::Deserialize;
use zidren_actions::{Context, Data, Error, Form, Result, invalid, json};

#[derive(Deserialize)]
struct Address {
    email: String,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Deserialize)]
struct Reset {
    code: String,
    password: String,
    confirmation: String,
}

pub fn load(ctx: &Context) -> Result<Data> {
    let signed_in = ctx.user.is_some();
    Ok(json!({
        "signed_in": signed_in,
        "guest": signed_in && ctx.is_guest()?,
        "verified": signed_in && ctx.email_verified()?,
        "email": ctx.user.as_ref().map(|user| &user.email),
        "enabled": ctx.mail_enabled(),
        "preview": ctx.mail_preview(),
    }))
}

pub fn action(ctx: &mut Context, name: &str, form: &Form) -> Result<()> {
    match name {
        "logout" => {
            ctx.logout()?;
            ctx.success("You signed out.");
            return ctx.redirect("/");
        }
        "send_verification" => {
            ctx.request_verification()?;
            ctx.success("Check your inbox for a verification code.");
        }
        "verify" => ctx.verify_email(&form.parse::<Code>()?.code)?,
        "forgot" if ctx.user.is_none() => {
            ctx.request_password_reset(&form.parse::<Address>()?.email)?;
            ctx.success("If the account exists, a reset code is on its way.");
        }
        "reset" if ctx.user.is_none() => {
            let input: Reset = form.parse()?;
            if input.password != input.confirmation {
                return Err(invalid("Passwords do not match."));
            }
            ctx.reset_password(&input.code, &input.password)?;
            ctx.success("Password updated. Sign in with your new password.");
        }
        _ => return Err(Error::Forbidden),
    }
    Ok(())
}
