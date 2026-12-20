//! Email auth for HTTP handlers using Zidren's PostgreSQL identity tables.
use super::{Context, Data, Error, Result, credentials, invalid, json};
use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use sha2::{Digest, Sha256};

pub struct User {
    pub id: i64,
    pub email: String,
}

fn digest(value: &str) -> String {
    format!("{:x}", Sha256::digest(value.as_bytes()))
}

fn random() -> [u8; 32] {
    let mut bytes = [0; 32];
    #[cfg(target_arch = "wasm32")]
    {
        #[link(wasm_import_module = "zidren")]
        unsafe extern "C" {
            fn random_bytes(ptr: *mut u8, len: usize);
        }
        // The Worker fills this live slice with crypto.getRandomValues synchronously.
        unsafe { random_bytes(bytes.as_mut_ptr(), bytes.len()) };
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use rand_core::{OsRng, RngCore};
        OsRng.fill_bytes(&mut bytes);
    }
    bytes
}

fn hash(password: &str) -> Result<String> {
    let salt = SaltString::encode_b64(&random()[..16])
        .map_err(|_| Error::Internal("Salt failed".into()))?;
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|value| value.to_string())
        .map_err(|_| Error::Internal("Password hash failed".into()))
}

impl Context {
    async fn current_account(&self) -> Result<Option<User>> {
        let Some(token) = &self.session.token else {
            return Ok(None);
        };
        let rows = self
            .sql(
                "SELECT u.id::text AS id, u.email FROM zidren_sessions s
            JOIN zidren_users u ON u.id=s.user_id WHERE s.token_hash=$1
            AND s.expires>extract(epoch FROM now())",
                &[&digest(token)],
            )
            .await?;
        rows.first()
            .map(|row| {
                Ok(User {
                    id: row["id"]
                        .as_str()
                        .and_then(|v| v.parse().ok())
                        .ok_or(Error::Forbidden)?,
                    email: row["email"].as_str().ok_or(Error::Forbidden)?.to_owned(),
                })
            })
            .transpose()
    }

    pub async fn require_user(&self) -> Result<User> {
        self.current_account().await?.ok_or(Error::Forbidden)
    }

    pub async fn session_info(&self) -> Result<Data> {
        Ok(match self.current_account().await? {
            Some(user) => json!({"signed_in":true,"user":{"id":user.id,"email":user.email}}),
            None => json!({"signed_in":false,"user":null}),
        })
    }

    pub async fn sign_out(&self, _: Data) -> Result<Data> {
        if let Some(token) = &self.session.token {
            self.sql(
                "DELETE FROM zidren_sessions WHERE token_hash=$1 RETURNING token_hash",
                &[&digest(token)],
            )
            .await?;
        }
        self.session.set("");
        Ok(json!({"signed_in":false}))
    }

    pub async fn sign_up_email(&self, input: Data) -> Result<Data> {
        self.email_session(input, true).await
    }

    pub async fn sign_in_email(&self, input: Data) -> Result<Data> {
        self.email_session(input, false).await
    }

    async fn email_session(&self, input: Data, register: bool) -> Result<Data> {
        const INVALID: &str = "Invalid email or password.";
        let email = credentials::normalize(input["email"].as_str().unwrap_or_default())?;
        let password = input["password"].as_str().ok_or_else(|| invalid(INVALID))?;
        if register {
            credentials::validate_password(password)?;
        }
        if password.is_empty() || password.len() > 512 {
            return Err(invalid(INVALID));
        }
        let bucket = digest(&email);
        let allowed = self.sql("INSERT INTO zidren_attempts AS a (account,attempts,expires)
            VALUES ($1,1,extract(epoch FROM now())::bigint+300)
            ON CONFLICT(account) DO UPDATE SET
            attempts=CASE WHEN a.expires<=extract(epoch FROM now()) THEN 1 ELSE a.attempts+1 END,
            expires=CASE WHEN a.expires<=extract(epoch FROM now()) THEN excluded.expires ELSE a.expires END
            WHERE a.attempts<8 OR a.expires<=extract(epoch FROM now()) RETURNING attempts", &[&bucket]).await?;
        if allowed.is_empty() {
            return Err(Error::RateLimited);
        }

        let hash = if register {
            hash(password)?
        } else {
            let rows = self
                .sql(
                    "SELECT password_hash FROM zidren_users WHERE email=$1 AND password_hash<>''",
                    &[&email],
                )
                .await?;
            let Some(stored) = rows.first().and_then(|row| row["password_hash"].as_str()) else {
                let _ = hash(password)?;
                return Err(invalid(INVALID));
            };
            credentials::verify_password(password, stored, INVALID)?;
            stored.to_owned()
        };
        let token = format!("{:x}", Sha256::digest(random()));
        let previous = self
            .session
            .token
            .as_deref()
            .map(digest)
            .unwrap_or_default();
        let device = format!("{:x}", Sha256::digest(random()));
        // Recheck the credentials when issuing the session. Refuse password-only
        // access to accounts that require a second factor.
        macro_rules! issue {
            ($account:literal) => { concat!("WITH account AS (", $account, "),
                issued AS (INSERT INTO zidren_sessions(token_hash,user_id,expires)
                  SELECT $3,id,extract(epoch FROM now())::bigint+604800 FROM account RETURNING token_hash),
                revoke AS (DELETE FROM zidren_sessions WHERE (token_hash=$4 OR expires<=extract(epoch FROM now()))
                  AND EXISTS(SELECT 1 FROM issued)),
                reset_attempts AS (DELETE FROM zidren_attempts WHERE account=$5 AND EXISTS(SELECT 1 FROM issued))
                INSERT INTO zidren_session_devices(session,public_id,device)
                SELECT token_hash,$6,'Browser' FROM issued RETURNING public_id") };
        }
        let statement = if register {
            issue!(
                "INSERT INTO zidren_users(email,password_hash) VALUES ($1,$2) ON CONFLICT(email) DO NOTHING RETURNING id"
            )
        } else {
            issue!(
                "SELECT id FROM zidren_users WHERE email=$1 AND password_hash=$2 AND NOT EXISTS
                (SELECT 1 FROM zidren_totp WHERE user_id=zidren_users.id) FOR UPDATE"
            )
        };
        let rows = self
            .sql(
                statement,
                &[
                    &email,
                    &hash,
                    &digest(&token),
                    &previous,
                    &bucket,
                    &device[..32],
                ],
            )
            .await?;
        if rows.is_empty() {
            return Err(invalid(if register {
                "Unable to create account. Try signing in."
            } else {
                INVALID
            }));
        }
        self.session.set(&token);
        Ok(json!({"signed_in":true}))
    }
}
