//! Discoverable passkeys. The browser only receives public options. Ceremony
//! state stays in SQLite and is consumed even when verification fails.
use super::identity::Transaction;
use super::*;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::{io, net::SocketAddr};
use webauthn_rs::prelude::*;

pub(super) struct Provider {
    web: Webauthn,
    origin: String,
}

impl Provider {
    fn new(raw: &str, secure: bool, local: bool) -> io::Result<Self> {
        let bad = || {
            io::Error::other(
                "Set ZIDREN_PASSKEY_ORIGIN to an HTTPS origin with a DNS name and enable ZIDREN_HTTPS=1. HTTP is only supported on localhost.",
            )
        };
        let url = Url::parse(raw).map_err(|_| bad())?;
        let domain = url.domain().ok_or_else(bad)?;
        if !(secure && url.scheme() == "https"
            || !secure && local && url.scheme() == "http" && domain == "localhost")
            || !url.username().is_empty()
            || url.password().is_some()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
            || domain.ends_with('.')
        {
            return Err(bad());
        }
        let web = WebauthnBuilder::new(domain, &url)
            .map_err(|_| bad())?
            .rp_name(domain)
            .build()
            .map_err(|_| bad())?;
        Ok(Self {
            web,
            origin: url.origin().ascii_serialization(),
        })
    }

    pub(super) fn accepts(&self, headers: &HeaderMap, write: bool) -> bool {
        let Some((_, host)) = self.origin.split_once("://") else {
            return false;
        };
        headers.get(header::HOST).is_some_and(|h| h == host)
            && (!write
                || headers
                    .get(header::ORIGIN)
                    .is_some_and(|o| o == self.origin.as_str()))
    }
}

pub(super) fn configure(
    addr: SocketAddr,
    secure: bool,
    dev: bool,
) -> io::Result<Option<Arc<Provider>>> {
    let local = addr.ip().is_loopback();
    let raw = match std::env::var("ZIDREN_PASSKEY_ORIGIN") {
        Ok(value) => value,
        Err(std::env::VarError::NotPresent) if dev && local && !secure => {
            format!("http://localhost:{}", addr.port())
        }
        Err(std::env::VarError::NotPresent) => return Ok(None),
        Err(e) => return Err(io::Error::other(e)),
    };
    Provider::new(&raw, secure, local).map(Arc::new).map(Some)
}

#[derive(Serialize)]
pub struct PasskeyInfo {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

pub(super) fn list(ctx: &Context) -> Result<Vec<PasskeyInfo>> {
    let Some(user) = &ctx.user else {
        return Ok(Vec::new());
    };
    let mut stmt = ctx.identity().prepare("SELECT public_id,name,datetime(created,'unixepoch') FROM zidren_passkeys WHERE user_id=?1 ORDER BY created DESC,public_id")?;
    let rows = stmt.query_map([user.id], |r| {
        Ok(PasskeyInfo {
            id: r.get(0)?,
            name: r.get(1)?,
            created_at: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn rejected() -> Error {
    invalid("Could not verify this passkey. Start again.")
}

fn encode(value: &impl Serialize) -> Result<String> {
    serde_json::to_string(value).map_err(|_| Error::Internal("Could not store passkey.".into()))
}

fn decode_json<T: serde::de::DeserializeOwned>(data: &str) -> Result<T> {
    serde_json::from_str(data).map_err(|_| rejected())
}

fn provider(ctx: &Context) -> Result<Arc<Provider>> {
    ctx.passkeys.clone().ok_or(Error::Forbidden)
}

#[derive(Serialize, Deserialize)]
enum Ceremony {
    Register {
        owner: i64,
        name: String,
        state: PasskeyRegistration,
    },
    Login(DiscoverableAuthentication),
}

fn store(db: &identity::Identity<'_>, session: &str, state: Ceremony) -> Result<()> {
    db.execute(
        "DELETE FROM zidren_passkey_challenges WHERE expires<=unixepoch()",
        [],
    )?;
    db.execute(
        "INSERT OR REPLACE INTO zidren_passkey_challenges VALUES(?1,?2,unixepoch()+120)",
        params![session, encode(&state)?],
    )?;
    Ok(())
}

fn take(ctx: &Context) -> Result<Ceremony> {
    // This statement commits before signature checks or session rotation.
    let data: String = ctx
        .identity()
        .query_row(
            "DELETE FROM zidren_passkey_challenges
        WHERE session=?1 AND expires>unixepoch() RETURNING state",
            [digest(&ctx.token)],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(rejected)?;
    decode_json(&data)
}

fn changed(tx: &Transaction<'_>, id: i64) -> Result<()> {
    tx.execute("DELETE FROM zidren_sessions WHERE user_id=?1", [id])?;
    tx.execute("DELETE FROM zidren_codes WHERE user_id=?1", [id])?;
    tx.execute(
        "DELETE FROM zidren_attempts WHERE account IN (?1,?2)",
        params![
            digest(&format!("factor-password:{id}")),
            digest(&format!("factor-code:{id}"))
        ],
    )?;
    Ok(())
}

impl AuthMut<'_> {
    /// Return public creation options, keeping the registration state server-side.
    pub fn begin_passkey_registration(
        &mut self,
        current_password: &str,
        name: &str,
        code: &str,
    ) -> Result<Data> {
        let ctx = &mut *self.0;
        let rp = provider(ctx)?;
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
            return Err(invalid("Enter a passkey name of up to 64 characters."));
        }
        let user = two_factor::password(ctx, current_password)?;
        ctx.identity().execute(
            "INSERT OR IGNORE INTO zidren_passkey_users VALUES(?1,lower(hex(randomblob(16))))",
            [user.id],
        )?;
        let handle: String = ctx.identity().query_row(
            "SELECT handle FROM zidren_passkey_users WHERE user_id=?1",
            [user.id],
            |r| r.get(0),
        )?;
        let mut stmt = ctx
            .identity()
            .prepare("SELECT credential_id FROM zidren_passkeys WHERE user_id=?1")?;
        let exclude = stmt
            .query_map([user.id], |r| r.get::<_, CredentialID>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if exclude.len() >= 10 {
            return Err(invalid("Remove a passkey before adding another."));
        }
        let (options, state) = rp
            .web
            .start_passkey_registration(
                Uuid::parse_str(&handle).map_err(|_| rejected())?,
                &user.email,
                &user.email,
                Some(exclude),
            )
            .map_err(|_| rejected())?;
        let mut public = json!(options)["publicKey"].take();
        // Username-less sign-in requires a discoverable credential.
        public["authenticatorSelection"]["residentKey"] = "required".into();
        public["authenticatorSelection"]["requireResidentKey"] = true.into();
        // Authenticate before the OS creates a persistent credential. A failed
        // second-factor check must not leave an unusable key on the device.
        ctx.limit(&format!("factor-code:{}", user.id))?;
        let session = digest(&ctx.token);
        let tx = ctx
            .identity()
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        sessions::active(&tx, user.id, &session)?;
        two_factor::check_login(&tx, user.id, ctx.factor_key.as_deref(), code)?;
        store(
            &tx,
            &session,
            Ceremony::Register {
                owner: user.id,
                name: name.into(),
                state,
            },
        )?;
        tx.commit()?;
        Ok(public)
    }

    pub fn finish_passkey_registration(&mut self, credential: &str) -> Result<()> {
        let ctx = &mut *self.0;
        let rp = provider(ctx)?;
        let user = ctx.require_user()?.clone();
        let Ceremony::Register { owner, name, state } = take(ctx)? else {
            return Err(rejected());
        };
        if user.id != owner {
            return Err(Error::Forbidden);
        }
        let response: RegisterPublicKeyCredential = decode_json(credential)?;
        let key = rp
            .web
            .finish_passkey_registration(&response, &state)
            .map_err(|_| rejected())?;
        let session = digest(&ctx.token);
        ctx.rotate_with(|tx| {
            sessions::active(tx, owner, &session)?;
            let id: &[u8] = key.cred_id().as_ref();
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM zidren_passkeys WHERE user_id=?1",
                [owner],
                |row| row.get(0),
            )?;
            if count >= 10 {
                return Err(rejected());
            }
            if tx.execute(
                "INSERT INTO zidren_passkeys(credential_id,public_id,user_id,name,data,created)
                VALUES(?1,lower(hex(randomblob(16))),?2,?3,?4,unixepoch())
                ON CONFLICT(credential_id) DO NOTHING",
                params![id, owner, name, encode(&key)?],
            )? != 1
            {
                return Err(rejected());
            }
            changed(tx, owner)?;
            Ok(Some(user))
        })
    }

    pub fn begin_passkey_sign_in(&mut self) -> Result<Data> {
        let ctx = &mut *self.0;
        let rp = provider(ctx)?;
        if ctx.user.is_some() {
            return Err(Error::Forbidden);
        }
        ctx.limit(&format!("passkey:{}", digest(&ctx.token)))?;
        let (options, state) = rp
            .web
            .start_discoverable_authentication()
            .map_err(|_| rejected())?;
        store(&ctx.identity(), &digest(&ctx.token), Ceremony::Login(state))?;
        Ok(json!(options)["publicKey"].take())
    }

    pub fn finish_passkey_sign_in(&mut self, credential: &str, code: &str) -> Result<()> {
        let ctx = &mut *self.0;
        let rp = provider(ctx)?;
        if ctx.user.is_some() {
            return Err(Error::Forbidden);
        }
        let Ceremony::Login(state) = take(ctx)? else {
            return Err(rejected());
        };
        let response: PublicKeyCredential = decode_json(credential)?;
        let (handle, id) = rp
            .web
            .identify_discoverable_authentication(&response)
            .map_err(|_| rejected())?;
        let (user, stored): (User, String) = ctx
            .identity()
            .query_row(
                "SELECT u.id,u.email,p.data FROM zidren_passkeys p
             JOIN zidren_users u ON u.id=p.user_id JOIN zidren_passkey_users h ON h.user_id=u.id
             WHERE p.credential_id=?1 AND h.handle=?2 AND u.password_hash<>''",
                params![id, handle.simple().to_string()],
                |r| {
                    Ok((
                        User {
                            id: r.get(0)?,
                            email: r.get(1)?,
                        },
                        r.get(2)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(rejected)?;
        let mut key: Passkey = decode_json(&stored)?;
        let result = rp
            .web
            .finish_discoverable_authentication_v2(&response, state, &key)
            .map_err(|_| rejected())?;
        if !result.user_verified() || key.update_credential(&result).is_none() {
            return Err(rejected());
        }
        let bucket = format!("factor-code:{}", user.id);
        let factor = ctx.factor_key.clone();
        let session = digest(&ctx.token);
        ctx.limit(&bucket)?;
        ctx.rotate_with(|tx| {
            // Compare-and-swap closes the gap between signature verification and
            // login if the key was revoked, used again, or the session expired.
            if tx.execute(
                "UPDATE zidren_passkeys SET data=?1
                WHERE credential_id=?2 AND user_id=?3 AND data=?4 AND EXISTS(
                    SELECT 1 FROM zidren_sessions WHERE token_hash=?5 AND user_id IS NULL AND expires>unixepoch())",
                params![encode(&key)?, id, user.id, stored, session],
            )? != 1 {
                return Err(rejected());
            }
            two_factor::check_login(tx, user.id, factor.as_deref(), code)?;
            tx.execute("DELETE FROM zidren_attempts WHERE account=?1",[digest(&bucket)])?;
            Ok(Some(user))
        })
    }

    pub fn remove_passkey(&mut self, id: &str, current_password: &str, code: &str) -> Result<()> {
        let ctx = &mut *self.0;
        let user = two_factor::password(ctx, current_password)?;
        let session = digest(&ctx.token);
        let factor = ctx.factor_key.clone();
        ctx.limit(&format!("factor-code:{}", user.id))?;
        ctx.rotate_with(|tx| {
            sessions::active(tx, user.id, &session)?;
            two_factor::check_login(tx, user.id, factor.as_deref(), code)?;
            if tx.execute(
                "DELETE FROM zidren_passkeys WHERE public_id=?1 AND user_id=?2",
                params![id, user.id],
            )? != 1
            {
                return Err(Error::Forbidden);
            }
            changed(tx, user.id)?;
            Ok(Some(user))
        })
    }
}

#[derive(Deserialize)]
pub(super) struct Removal {
    pub id: String,
    pub current_password: String,
    #[serde(default)]
    pub code: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Input {
    name: String,
    current_password: String,
    code: String,
    credential: Option<String>,
}

pub(super) fn submit(ctx: &mut Context, action: &str, form: &Form) -> Result<Option<Data>> {
    let input: Input = form.parse()?;
    let mut auth = ctx.auth_mut();
    let register = action == "auth.register_passkey";
    if let Some(credential) = input.credential {
        if register {
            auth.finish_passkey_registration(&credential)?;
            ctx.success("Passkey added.");
        } else {
            auth.finish_passkey_sign_in(&credential, &input.code)?;
        }
        Ok(None)
    } else if register {
        auth.begin_passkey_registration(&input.current_password, &input.name, &input.code)
            .map(Some)
    } else {
        auth.begin_passkey_sign_in().map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_origin_and_host_are_required_on_writes() {
        let rp = Provider::new("https://id.example.org", true, false).unwrap();
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, "id.example.org".parse().unwrap());
        assert!(rp.accepts(&headers, false));
        assert!(!rp.accepts(&headers, true));
        for other in [
            "https://sub.id.example.org",
            "https://id.example.org:444",
            "http://id.example.org",
            "null",
        ] {
            headers.insert(header::ORIGIN, other.parse().unwrap());
            assert!(!rp.accepts(&headers, true));
        }
        headers.insert(header::ORIGIN, "https://id.example.org".parse().unwrap());
        assert!(rp.accepts(&headers, true));
        headers.insert(header::HOST, "elsewhere.example.org".parse().unwrap());
        assert!(!rp.accepts(&headers, true));
    }

    #[test]
    fn local_development_is_limited_to_localhost() {
        assert!(Provider::new("http://localhost:3000", false, true).is_ok());
        assert!(Provider::new("http://localhost:3000", false, false).is_err());
        assert!(Provider::new("http://example.org", false, true).is_err());
        assert!(Provider::new("https://example.org", false, true).is_err());
        for origin in [
            "https://user@example.org",
            "https://example.org/path",
            "https://127.0.0.1",
            "https://example.org?q=1",
            "https://example.org#fragment",
        ] {
            assert!(Provider::new(origin, true, false).is_err());
        }
    }
}
