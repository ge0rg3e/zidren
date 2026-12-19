use super::*;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use rand_core::{OsRng, RngCore};
use rusqlite::{Connection, OptionalExtension, params};

#[derive(Debug, Clone, serde::Serialize)]
pub struct User {
    pub id: i64,
    pub email: String,
}
pub struct Context {
    pub db: Connection,
    pub(crate) remote: Option<identity::Remote>,
    pub orm: Orm,
    pub params: Params,
    pub query: Query,
    pub user: Option<User>,
    pub(super) token: String,
    pub(super) device: String,
    pub(super) passkeys: Option<Arc<passkeys::Provider>>,
    pub(super) factor_key: Option<Arc<two_factor::Key>>,
    pub(super) recovery_codes: Vec<String>,
    pub(super) organization_changed: bool,
    pub(super) changed: bool,
    pub(super) mailer: mail::Mailer,
    providers: Arc<[AuthProvider]>,
    pub(super) notice: String,
    pub(super) redirect: Option<Uri>,
}
pub(super) fn random_token() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn csrf_for(token: &str) -> String {
    digest(&format!("csrf:{token}"))
}

impl Context {
    /// Access the configured Stripe billing client for this authenticated request.
    pub fn stripe(&self) -> crate::stripe::Stripe<'_> {
        crate::stripe::Stripe::new(self)
    }
    pub(super) fn start(
        db: Connection,
        orm: Orm,
        params: Params,
        query: Query,
        token: Option<&str>,
        mailer: mail::Mailer,
        providers: Arc<[AuthProvider]>,
    ) -> Result<Self> {
        let mut ctx = Self::without_session(db, orm, params, query, mailer, providers)?;
        ctx.resume(token)?;
        Ok(ctx)
    }
    pub(super) fn without_session(
        db: Connection,
        orm: Orm,
        params: Params,
        query: Query,
        mailer: mail::Mailer,
        providers: Arc<[AuthProvider]>,
    ) -> Result<Self> {
        let remote = identity::Remote::from_orm(&orm)?;
        if remote.is_some() {
            // Prevent accidental writes to the request-local parameter codec.
            db.pragma_update(None, "query_only", true)?;
        }
        Ok(Self {
            remote,
            db,
            orm,
            params,
            query,
            user: None,
            token: String::new(),
            device: "Unknown device".into(),
            passkeys: None,
            factor_key: None,
            recovery_codes: Vec::new(),
            organization_changed: false,
            changed: false,
            mailer,
            providers,
            notice: String::new(),
            redirect: None,
        })
    }

    fn resume(&mut self, token: Option<&str>) -> Result<()> {
        let ctx = self;
        if let Some(token) =
            token.filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            let found=ctx.identity().query_row("SELECT u.id,u.email FROM zidren_sessions s LEFT JOIN zidren_users u ON u.id=s.user_id WHERE token_hash=?1 AND expires>unixepoch()",[digest(token)],|r|{
                Ok(match r.get::<_,Option<i64>>(0)?{
                    Some(id)=>Some(User{id,email:r.get(1)?}),
                    None=>None
                })
            }).optional()?;
            if let Some(user) = found {
                ctx.user = user;
                ctx.token = token.into();
                return Ok(());
            }
        }
        if let Some(remote) = &ctx.remote
            && let Some(token) = remote.create_anonymous()?
        {
            ctx.token = token;
            ctx.changed = true;
            return Ok(());
        }
        ctx.rotate(None)
    }
    /// Enabled sign-in choices, safe to serialize into the page.
    pub fn auth_providers(&self) -> &[AuthProvider] {
        &self.providers
    }

    fn rotate(&mut self, user: Option<User>) -> Result<()> {
        self.rotate_with(|_| Ok(user))
    }

    pub(super) fn rotate_with(
        &mut self,
        resolve: impl FnOnce(&identity::Transaction<'_>) -> Result<Option<User>>,
    ) -> Result<()> {
        let token = random_token();
        let tx = self
            .identity()
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let user = resolve(&tx)?;
        tx.execute(
            "DELETE FROM zidren_sessions WHERE token_hash=?1 OR expires<=unixepoch()",
            [digest(&self.token)],
        )?;
        let ttl = if user.is_some() {
            sessions::LIFETIME
        } else {
            3600
        };
        tx.execute(
            "INSERT INTO zidren_sessions VALUES(?1,?2,unixepoch()+?3)",
            params![digest(&token), user.as_ref().map(|u| u.id), ttl],
        )?;
        if user.is_some() {
            tx.execute(
                "INSERT INTO zidren_session_devices(session,public_id,device)
                 VALUES(?1,lower(hex(randomblob(16))),?2)",
                params![digest(&token), self.device],
            )?;
        }
        tx.commit()?;
        self.user = user;
        self.token = token;
        self.changed = true;
        Ok(())
    }
    pub(super) fn csrf(&self) -> String {
        csrf_for(&self.token)
    }
    pub fn require_user(&self) -> Result<&User> {
        self.user.as_ref().ok_or(Error::Forbidden)
    }
    pub fn is_guest(&self) -> Result<bool> {
        let id = self.require_user()?.id;
        Ok(self.identity().query_row(
            "SELECT EXISTS(SELECT 1 FROM zidren_guests WHERE id=?1)",
            [id],
            |r| r.get(0),
        )?)
    }
    pub fn guest(&mut self) -> Result<()> {
        if self.user.is_some() {
            return Err(Error::Forbidden);
        }
        let tx = self.identity().transaction()?;
        tx.execute("DELETE FROM zidren_users WHERE id IN (SELECT id FROM zidren_guests WHERE expires<=unixepoch())",[])?;
        let email = format!("guest-{}@example.invalid", random_token());
        tx.execute(
            "INSERT INTO zidren_users(email,password_hash) VALUES(?1,'')",
            [&email],
        )?;
        let id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO zidren_guests VALUES (?1,unixepoch()+604800)",
            [id],
        )?;
        tx.commit()?;
        self.rotate(Some(User { id, email }))
    }
    pub fn logout(&mut self) -> Result<()> {
        if self.is_guest()? {
            self.identity().execute(
                "DELETE FROM zidren_users WHERE id=?1",
                [self.require_user()?.id],
            )?;
        }
        self.rotate(None)
    }
    pub(super) fn limit(&self, email: &str) -> Result<()> {
        self.identity()
            .execute("DELETE FROM zidren_attempts WHERE expires<=unixepoch()", [])?;
        let changes = self.identity().execute(
            "INSERT INTO zidren_attempts VALUES(?1,1,unixepoch()+300)
            ON CONFLICT(account) DO UPDATE SET attempts=attempts+1 WHERE attempts<8",
            [digest(email)],
        )?;
        if changes == 0 {
            return Err(invalid("Too many attempts. Try again in five minutes."));
        }
        Ok(())
    }
    pub fn register(&mut self, email: &str, password: &str) -> Result<()> {
        let email = normalize(email)?;
        if email.parse::<lettre::Address>().is_err() {
            return Err(invalid("Enter a valid email address."));
        }
        validate_password(password)?;
        self.limit(&email)?;
        let hash = hash_password(password)?;
        let changes=self.identity().execute("INSERT INTO zidren_users(email,password_hash) VALUES(?1,?2) ON CONFLICT(email) DO NOTHING",params![email,hash])?;
        if changes == 0 {
            return Err(invalid("Unable to create account. Try signing in."));
        }
        let id = self.identity().last_insert_rowid();
        self.rotate(Some(User { id, email }))
    }
    pub fn login(&mut self, email: &str, password: &str) -> Result<()> {
        self.login_with_code(email, password, "")
    }

    pub fn login_with_code(&mut self, email: &str, password: &str, code: &str) -> Result<()> {
        let email = normalize(email)?;
        self.limit(&email)?;
        if password.len() > 512 {
            return Err(invalid("Invalid email or password."));
        }
        let found: Option<(i64, String)> = self
            .identity()
            .query_row(
                "SELECT id,password_hash FROM zidren_users WHERE email=?1 AND password_hash<>''",
                [&email],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((id, hash)) = found else {
            // Spend the same password hashing work for unregistered accounts.
            let _ = Argon2::default()
                .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng));
            return Err(invalid("Invalid email or password."));
        };
        verify_password(password, &hash, "Invalid email or password.")?;
        let key = self.factor_key.clone();
        self.rotate_with(|tx| {
            // Recheck the password hash and factor under the same lock as session issuance.
            if !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_users WHERE id=?1 AND password_hash=?2 AND email=?3)",
                params![id, hash, email], |row| row.get::<_,bool>(0),
            )? {
                return Err(invalid("Invalid email or password."));
            }
            two_factor::check_login(tx, id, key.as_deref(), code)?;
            tx.execute("DELETE FROM zidren_attempts WHERE account=?1", [digest(&email)])?;
            Ok(Some(User { id, email }))
        })
    }

    /// Replace the password and all sessions atomically, issuing a fresh session to this caller.
    pub fn change_password(&mut self, current_password: &str, new_password: &str) -> Result<()> {
        let user = self.require_user()?.clone();
        let hash: String = self
            .identity()
            .query_row(
                "SELECT password_hash FROM zidren_users WHERE id=?1 AND password_hash<>''",
                [user.id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::Forbidden)?;
        validate_password(new_password)?;
        let bucket = format!("change-password:{}", user.id);
        self.limit(&bucket)?;
        verify_password(current_password, &hash, "Incorrect current password.")?;
        if current_password == new_password {
            return Err(invalid("Choose a different password."));
        }
        let replacement = hash_password(new_password)?;
        let caller = digest(&self.token);
        self.rotate_with(|tx| {
            // Hashing runs outside the write lock. Reject a concurrent credential
            // change, expiry or revocation before changing any account state.
            if tx.execute(
                "UPDATE zidren_users SET password_hash=?1
                 WHERE id=?2 AND password_hash=?3 AND email=?4
                 AND EXISTS(SELECT 1 FROM zidren_sessions
                            WHERE token_hash=?5 AND user_id=?2 AND expires>unixepoch())",
                params![replacement, user.id, hash, user.email, caller],
            )? != 1
            {
                return Err(Error::Forbidden);
            }
            tx.execute("DELETE FROM zidren_sessions WHERE user_id=?1", [user.id])?;
            tx.execute("DELETE FROM zidren_codes WHERE user_id=?1", [user.id])?;
            tx.execute(
                "DELETE FROM zidren_attempts WHERE account=?1",
                [digest(&bucket)],
            )?;
            Ok(Some(user))
        })
    }
}

pub(super) fn verify_password(password: &str, hash: &str, message: &str) -> Result<()> {
    if password.len() > 512 {
        return Err(invalid(message));
    }
    let parsed = PasswordHash::new(hash)
        .map_err(|_| Error::Internal("Invalid stored password hash".into()))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .map_err(|_| invalid(message))
}

pub(super) fn validate_password(password: &str) -> Result<()> {
    if password.chars().count() < 12 || password.len() > 512 {
        return Err(invalid("Use at least 12 characters and at most 512 bytes."));
    }
    Ok(())
}

pub(super) fn hash_password(password: &str) -> Result<String> {
    Argon2::default()
        .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|hash| hash.to_string())
        .map_err(|_| Error::Internal("Password hash failed".into()))
}

pub(super) fn normalize(email: &str) -> Result<String> {
    let email = email.trim().to_ascii_lowercase();
    if email.len() > 254
        || email.chars().any(char::is_whitespace)
        || !email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
    {
        return Err(invalid("Enter a valid email address."));
    }
    Ok(email)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn revoked_session_cannot_change_a_password_or_restore_access() {
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let context = || {
            Context::start(
                db::open(file.path()).unwrap(),
                Orm::test_pool(),
                Params::new(),
                Query::default(),
                None,
                mail::Mailer::Off,
                Arc::from([]),
            )
            .unwrap()
        };
        let mut caller = context();
        let mut other = context();
        let email = "test@example.org";
        let password = "original passphrase";
        caller.register(email, password).unwrap();
        other.login(email, password).unwrap();
        assert_eq!(other.auth_mut().revoke_other_sessions().unwrap(), 1);
        assert!(matches!(
            caller
                .auth_mut()
                .change_password(password, "different passphrase"),
            Err(Error::Forbidden)
        ));
        assert_eq!(other.auth().list_sessions().unwrap().len(), 1);
        context().login(email, password).unwrap();
        let mut guest = context();
        guest.guest().unwrap();
        assert!(!guest.auth().get_session().unwrap().unwrap().has_password);
        assert!(matches!(
            guest.change_password(password, "different passphrase"),
            Err(Error::Forbidden)
        ));
    }
}
