use super::*;
use auth::{hash_password, normalize, random_token, validate_password};
use rusqlite::{TransactionBehavior, params};

const VERIFY: &str = "verify";
const RESET: &str = "reset";

fn bad_code() -> Error {
    invalid("Invalid or expired code. Request a new one.")
}

impl Context {
    /// Display a one-time notice on the response to a successful action.
    pub fn success(&mut self, message: impl Into<String>) {
        self.notice = message.into();
    }

    pub fn email_verified(&self) -> Result<bool> {
        let user = self.require_user()?;
        Ok(self.identity().query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_verified WHERE user_id=?1 AND email=?2)",
            params![user.id, user.email],
            |r| r.get(0),
        )?)
    }

    pub fn request_verification(&mut self) -> Result<()> {
        if self.is_guest()? {
            return Err(Error::Forbidden);
        }
        if self.email_verified()? {
            return Err(invalid("Email already verified."));
        }
        let email = self.require_user()?.email.clone();
        self.issue(&email, VERIFY)
    }

    pub fn request_password_reset(&mut self, email: &str) -> Result<()> {
        self.issue(&normalize(email)?, RESET)
    }

    fn issue(&mut self, email: &str, purpose: &str) -> Result<()> {
        if !self.mail_enabled() {
            return Err(invalid("Email delivery is disabled."));
        }
        let to = email
            .parse()
            .map_err(|_| invalid("Enter a valid email address."))?;
        self.limit(&format!("{purpose}:{email}"))?;
        let code = random_token()[..32].to_owned();
        let hash = digest(&code);
        let tx = self
            .identity()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute("DELETE FROM zidren_codes WHERE expires<=unixepoch()", [])?;
        let issued = tx.execute(
            "INSERT OR REPLACE INTO zidren_codes(user_id,email,purpose,code_hash,expires)
             SELECT id,email,?2,?3,unixepoch()+900 FROM zidren_users WHERE email=?1 AND password_hash<>''",
            params![email,purpose,hash])?;
        tx.commit()?;
        if issued != 0 {
            let subject = if purpose == VERIFY {
                "Verify your email"
            } else {
                "Reset your password"
            };
            if self
                .mailer
                .send(mail::Mail {
                    to,
                    subject,
                    code,
                    intro: None,
                })
                .is_err()
            {
                eprintln!("Zidren could not queue an account email");
                self.identity()
                    .execute("DELETE FROM zidren_codes WHERE code_hash=?1", [hash])?;
                if purpose == VERIFY {
                    return Err(invalid("Could not send email. Try again later."));
                }
            }
        }
        Ok(())
    }

    pub fn verify_email(&mut self, code: &str) -> Result<()> {
        let user = self.require_user()?.clone();
        let tx = self.identity().transaction()?;
        let used = tx.execute(
            "DELETE FROM zidren_codes WHERE user_id=?1 AND email=?2 AND purpose=?3
            AND code_hash=?4 AND expires>unixepoch()",
            params![user.id, user.email, VERIFY, digest(code.trim())],
        )?;
        if used != 1 {
            return Err(bad_code());
        }
        tx.execute(
            "INSERT OR REPLACE INTO zidren_verified VALUES(?1,?2,unixepoch())",
            params![user.id, user.email],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub fn reset_password(&mut self, code: &str, password: &str) -> Result<()> {
        if self.user.is_some() {
            return Err(Error::Forbidden);
        }
        validate_password(password)?;
        let hash = digest(code.trim());
        // Reject invalid codes before hashing. Recheck under the write lock after Argon2.
        let id:i64 = self.identity().query_row(
            "SELECT user_id FROM zidren_codes WHERE code_hash=?1 AND purpose=?2 AND expires>unixepoch()",
            params![hash,RESET],|r|r.get(0)).optional()?.ok_or_else(bad_code)?;
        let password_hash = hash_password(password)?;
        let tx = self.identity().transaction()?;
        if tx.execute("UPDATE zidren_users SET password_hash=?1 WHERE id=?2 AND email IN
            (SELECT email FROM zidren_codes WHERE user_id=?2 AND code_hash=?3 AND purpose=?4 AND expires>unixepoch())",
            params![password_hash,id,hash,RESET])? != 1 {
            return Err(bad_code());
        }
        // Account recovery must also remove previously enrolled sign-in keys.
        tx.execute("DELETE FROM zidren_passkeys WHERE user_id=?1", [id])?;
        tx.execute("DELETE FROM zidren_sessions WHERE user_id=?1", [id])?;
        tx.execute("DELETE FROM zidren_codes WHERE user_id=?1", [id])?;
        tx.commit()?;
        Ok(())
    }
}
