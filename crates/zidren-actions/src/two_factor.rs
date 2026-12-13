//! Password-account second factors. No authenticated session exists between factors.
use super::*;
use data_encoding::{BASE32_NOPAD, HEXLOWER};
use rand_core::{OsRng, RngCore};
use ring::{aead, hmac};
use rusqlite::{Connection, Transaction, params};
use std::{
    fmt::Write as _,
    io::{self, Write as _},
};
use subtle::ConstantTimeEq;

pub(super) struct Key(aead::LessSafeKey);

#[derive(Default, serde::Serialize)]
pub struct TwoFactorSetup {
    pub pending: bool,
    pub secret: String,
    pub qr_path: String,
    pub view_box: String,
}

fn unavailable() -> Error {
    Error::Internal("Authenticator key unavailable.".into())
}
fn rejected() -> Error {
    invalid("Enter a new authenticator code or an unused recovery code.")
}

pub(super) fn configure(path: &Path, local: bool) -> io::Result<Option<Arc<Key>>> {
    let bad = || {
        io::Error::other(
            "Set ZIDREN_2FA_KEY to the original 32-byte key encoded as 64 lowercase hex characters.",
        )
    };
    let db = db::open(path).map_err(io::Error::other)?;
    let sample = db
        .query_row(
            "SELECT user_id,secret FROM zidren_totp LIMIT 1",
            [],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?)),
        )
        .optional()
        .map_err(io::Error::other)?;
    let bytes = match std::env::var("ZIDREN_2FA_KEY") {
        Ok(value) => HEXLOWER.decode(value.as_bytes()).map_err(|_| bad())?,
        Err(std::env::VarError::NotUnicode(_)) => return Err(bad()),
        Err(_) if local => {
            let file = Path::new(".zidren/2fa.key");
            if !file.try_exists()? {
                if sample.is_some() {
                    return Err(bad());
                }
                std::fs::create_dir_all(".zidren")?;
                let mut options = std::fs::OpenOptions::new();
                options.create_new(true).write(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::OpenOptionsExt;
                    options.mode(0o600);
                }
                options.open(file)?.write_all(&random::<32>())?;
            }
            std::fs::read(file)?
        }
        Err(_) if sample.is_none() => return Ok(None),
        Err(_) => return Err(bad()),
    };
    let key = Key(aead::LessSafeKey::new(
        aead::UnboundKey::new(&aead::AES_256_GCM, &bytes).map_err(|_| bad())?,
    ));
    if let Some((id, encrypted)) = sample {
        key.open(&encrypted, &format!("active:{id}"))
            .map_err(|_| bad())?;
    }
    Ok(Some(Arc::new(key)))
}

fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    OsRng.fill_bytes(&mut bytes);
    bytes
}

impl Key {
    fn seal(&self, seed: &[u8], label: &str) -> Result<Vec<u8>> {
        let nonce = random::<12>();
        let mut data = seed.to_vec();
        self.0
            .seal_in_place_append_tag(
                aead::Nonce::assume_unique_for_key(nonce),
                aead::Aad::from(label.as_bytes()),
                &mut data,
            )
            .map_err(|_| unavailable())?;
        let mut result = nonce.to_vec();
        result.extend(data);
        Ok(result)
    }
    fn open(&self, data: &[u8], label: &str) -> Result<Vec<u8>> {
        let (nonce, ciphertext) = data.split_at_checked(12).ok_or_else(unavailable)?;
        let mut buffer = ciphertext.to_vec();
        let seed = self
            .0
            .open_in_place(
                aead::Nonce::try_assume_unique_for_key(nonce).map_err(|_| unavailable())?,
                aead::Aad::from(label.as_bytes()),
                &mut buffer,
            )
            .map_err(|_| unavailable())?;
        Ok(seed.to_vec())
    }
}

fn totp(seed: &[u8], step: i64) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, seed);
    let tag = hmac::sign(&key, &step.to_be_bytes());
    let bytes = tag.as_ref();
    let offset = usize::from(bytes[19] & 15);
    let value = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap()) & 0x7fff_ffff;
    format!("{:06}", value % 1_000_000)
}

fn verify(tx: &Transaction<'_>, seed: &[u8], code: &str, last: i64) -> Result<i64> {
    let now: i64 = tx.query_row("SELECT unixepoch()/30", [], |row| row.get(0))?;
    let mut found = None;
    for step in [now - 1, now, now + 1] {
        let matches = totp(seed, step).as_bytes().ct_eq(code.trim().as_bytes());
        if bool::from(matches) && step > last {
            found = Some(step);
        }
    }
    found.ok_or_else(rejected)
}

pub(super) fn enabled(db: &Connection, user: i64) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM zidren_totp WHERE user_id=?1)",
        [user],
        |row| row.get(0),
    )?)
}

fn backup_hash(user: i64, code: &str) -> String {
    digest(&format!(
        "backup:{user}:{}",
        code.trim().to_ascii_uppercase().replace('-', "")
    ))
}

fn consume(tx: &Transaction<'_>, user: i64, key: &Key, code: &str) -> Result<()> {
    if code.trim().len() > 6 {
        return if tx.execute(
            "DELETE FROM zidren_backup_codes WHERE user_id=?1 AND code_hash=?2",
            params![user, backup_hash(user, code)],
        )? == 1
        {
            Ok(())
        } else {
            Err(rejected())
        };
    }
    let (cipher, last) = tx.query_row(
        "SELECT secret,last_step FROM zidren_totp WHERE user_id=?1",
        [user],
        |row| Ok((row.get::<_, Vec<u8>>(0)?, row.get::<_, i64>(1)?)),
    )?;
    let seed = key.open(&cipher, &format!("active:{user}"))?;
    let step = verify(tx, &seed, code, last)?;
    tx.execute(
        "UPDATE zidren_totp SET last_step=?1 WHERE user_id=?2",
        params![step, user],
    )?;
    Ok(())
}

pub(super) fn check_login(
    tx: &Transaction<'_>,
    user: i64,
    key: Option<&Key>,
    code: &str,
) -> Result<()> {
    if enabled(tx, user)? {
        consume(tx, user, key.ok_or_else(unavailable)?, code)?;
    }
    Ok(())
}

fn issue_codes(tx: &Transaction<'_>, user: i64) -> Result<Vec<String>> {
    tx.execute("DELETE FROM zidren_backup_codes WHERE user_id=?1", [user])?;
    let mut codes = Vec::new();
    for _ in 0..8 {
        let raw = BASE32_NOPAD.encode(&random::<10>());
        let code = format!(
            "{}-{}-{}-{}",
            &raw[..4],
            &raw[4..8],
            &raw[8..12],
            &raw[12..]
        );
        tx.execute(
            "INSERT INTO zidren_backup_codes VALUES(?1,?2)",
            params![user, backup_hash(user, &code)],
        )?;
        codes.push(code);
    }
    Ok(codes)
}

pub(super) fn password(ctx: &Context, value: &str) -> Result<User> {
    let user = ctx.require_user()?;
    let hash: String = ctx
        .db
        .query_row(
            "SELECT password_hash FROM zidren_users WHERE id=?1 AND password_hash<>''",
            [user.id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or(Error::Forbidden)?;
    ctx.limit(&format!("factor-password:{}", user.id))?;
    auth::verify_password(value, &hash, "Incorrect current password.")?;
    Ok(user.clone())
}

pub(super) fn active(tx: &Transaction<'_>, id: i64, session: &str) -> Result<()> {
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id=?2 AND expires>unixepoch())",
        params![session,id], |row|row.get::<_,bool>(0))? {
        return Err(Error::Forbidden);
    }
    Ok(())
}

pub(super) fn begin(ctx: &mut Context, current: &str) -> Result<()> {
    let key = ctx.factor_key.as_ref().ok_or_else(unavailable)?;
    let user = password(ctx, current)?;
    let session = digest(&ctx.token);
    let tx = ctx
        .db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    active(&tx, user.id, &session)?;
    if enabled(&tx, user.id)? {
        return Err(Error::Forbidden);
    }
    let sealed = key.seal(&random::<20>(), &format!("pending:{session}"))?;
    tx.execute(
        "DELETE FROM zidren_totp_setup WHERE expires<=unixepoch()",
        [],
    )?;
    tx.execute(
        "INSERT OR REPLACE INTO zidren_totp_setup VALUES(?1,?2,unixepoch()+600)",
        params![session, sealed],
    )?;
    tx.commit()?;
    Ok(())
}

fn pending(db: &Connection, session: &str) -> Result<Option<Vec<u8>>> {
    Ok(db
        .query_row(
            "SELECT secret FROM zidren_totp_setup WHERE session=?1 AND expires>unixepoch()",
            [session],
            |row| row.get(0),
        )
        .optional()?)
}

pub(super) fn setup(ctx: &Context) -> Result<Option<TwoFactorSetup>> {
    let Some(user) = ctx.user.as_ref() else {
        return Ok(None);
    };
    let session = digest(&ctx.token);
    let Some(data) = pending(&ctx.db, &session)? else {
        return Ok(None);
    };
    let key = ctx.factor_key.as_ref().ok_or_else(unavailable)?;
    let secret = BASE32_NOPAD.encode(&key.open(&data, &format!("pending:{session}"))?);
    let label = url::form_urlencoded::byte_serialize(user.email.as_bytes())
        .collect::<String>()
        .replace('+', "%20");
    let uri = format!(
        "otpauth://totp/Zidren:{label}?secret={secret}&issuer=Zidren&algorithm=SHA1&digits=6&period=30"
    );
    let qr = qrcode::QrCode::new(uri.as_bytes()).map_err(|_| unavailable())?;
    let mut qr_path = String::new();
    for y in 0..qr.width() {
        for x in 0..qr.width() {
            if qr[(x, y)] == qrcode::Color::Dark {
                write!(qr_path, "M{} {}h1v1h-1z", x + 4, y + 4).unwrap();
            }
        }
    }
    let side = qr.width() + 8;
    Ok(Some(TwoFactorSetup {
        pending: true,
        secret,
        qr_path,
        view_box: format!("0 0 {side} {side}"),
    }))
}

pub(super) enum Change<'a> {
    Confirm,
    Disable(&'a str),
    Regenerate(&'a str),
}

pub(super) fn change(ctx: &mut Context, change: Change<'_>, code: &str) -> Result<Vec<String>> {
    let key = ctx.factor_key.clone().ok_or_else(unavailable)?;
    let user = match change {
        Change::Confirm => ctx.require_user()?.clone(),
        Change::Disable(p) | Change::Regenerate(p) => password(ctx, p)?,
    };
    let id = user.id;
    ctx.limit(&format!("factor-code:{id}"))?;
    let session = digest(&ctx.token);
    let mut codes = Vec::new();
    ctx.rotate_with(|tx| {
        active(tx, id, &session)?;
        match change {
            Change::Confirm => {
                if enabled(tx, id)? {
                    return Err(Error::Forbidden);
                }
                let data =
                    pending(tx, &session)?.ok_or_else(|| invalid("Setup expired. Start again."))?;
                let seed = key.open(&data, &format!("pending:{session}"))?;
                let step = verify(tx, &seed, code, -1)?;
                let sealed = key.seal(&seed, &format!("active:{id}"))?;
                tx.execute(
                    "INSERT INTO zidren_totp VALUES(?1,?2,?3)",
                    params![id, sealed, step],
                )?;
                codes = issue_codes(tx, id)?;
            }
            Change::Disable(_) | Change::Regenerate(_) => {
                if !enabled(tx, id)? {
                    return Err(Error::Forbidden);
                }
                consume(tx, id, &key, code)?;
                if matches!(change, Change::Disable(_)) {
                    tx.execute("DELETE FROM zidren_totp WHERE user_id=?1", [id])?;
                } else {
                    codes = issue_codes(tx, id)?;
                }
            }
        }
        tx.execute("DELETE FROM zidren_sessions WHERE user_id=?1", [id])?;
        tx.execute("DELETE FROM zidren_codes WHERE user_id=?1", [id])?;
        tx.execute(
            "DELETE FROM zidren_attempts WHERE account IN (?1,?2)",
            params![
                digest(&format!("factor-code:{id}")),
                digest(&format!("factor-password:{id}"))
            ],
        )?;
        Ok(Some(user))
    })?;
    Ok(codes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_digit_suffix_of_rfc_6238_sha1_vectors() {
        let secret = b"12345678901234567890";
        for (seconds, expected) in [
            (59, "287082"),
            (1111111109, "081804"),
            (1234567890, "005924"),
            (20000000000, "353130"),
        ] {
            assert_eq!(totp(secret, seconds / 30), expected);
        }
    }

    #[test]
    fn encrypted_seeds_are_bound_to_the_key_and_account() {
        let key = || {
            Key(aead::LessSafeKey::new(
                aead::UnboundKey::new(&aead::AES_256_GCM, &random::<32>()).unwrap(),
            ))
        };
        let original = key();
        let seed = random::<20>();
        let mut ciphertext = original.seal(&seed, "active:1").unwrap();
        assert_eq!(original.open(&ciphertext, "active:1").unwrap(), seed);
        assert!(original.open(&ciphertext, "active:2").is_err());
        assert!(key().open(&ciphertext, "active:1").is_err());
        ciphertext[13] ^= 1;
        assert!(original.open(&ciphertext, "active:1").is_err());
    }

    #[tokio::test]
    async fn password_only_methods_cannot_issue_a_session_for_an_enrolled_user() {
        let db_file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(db_file.path(), &[]).unwrap();
        let mut ctx = Context::start(
            db::open(db_file.path()).unwrap(),
            Orm::test_pool(),
            Params::new(),
            Query::default(),
            None,
            mail::Mailer::Off,
            Arc::from([]),
        )
        .unwrap();
        let email = "test@example.invalid";
        let password = "original passphrase";
        ctx.factor_key = Some(Arc::new(Key(aead::LessSafeKey::new(
            aead::UnboundKey::new(&aead::AES_256_GCM, &random::<32>()).unwrap(),
        ))));
        ctx.register(email, password).unwrap();
        ctx.auth_mut().begin_two_factor(password).unwrap();
        let setup = ctx.auth().two_factor_setup().unwrap().unwrap();
        let step = ctx
            .db
            .query_row("SELECT unixepoch()/30", [], |row| row.get(0))
            .unwrap();
        let code = totp(&BASE32_NOPAD.decode(setup.secret.as_bytes()).unwrap(), step);
        ctx.auth_mut().confirm_two_factor(&code).unwrap();
        ctx.logout().unwrap();
        assert!(ctx.login(email, password).is_err());
        assert!(ctx.auth_mut().sign_in_email(email, password).is_err());
        assert!(ctx.auth().get_session().unwrap().is_none());
    }
}
