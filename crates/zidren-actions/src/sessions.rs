use super::*;
use rusqlite::{TransactionBehavior, params};

pub(super) const LIFETIME: i64 = 7 * 24 * 60 * 60;

/// Public metadata only. The id is independent of the cookie and its database hash.
#[derive(Debug, serde::Serialize)]
pub struct ActiveSession {
    pub id: String,
    pub current: bool,
    pub device: String,
    pub signed_in_at: String,
    pub expires_at: String,
}

// Keep only a coarse display hint. The user agent is untrusted and must never
// influence authorization or appear verbatim in another browser's session list.
pub(super) fn device_label(headers: &HeaderMap) -> String {
    let ua = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let find = |options: &[(&str, &'static str)]| {
        options
            .iter()
            .find_map(|(marker, name)| ua.contains(marker).then_some(*name))
    };
    let browser = find(&[
        ("Edg/", "Edge"),
        ("EdgiOS/", "Edge"),
        ("EdgA/", "Edge"),
        ("OPR/", "Opera"),
        ("Firefox/", "Firefox"),
        ("FxiOS/", "Firefox"),
        ("Chrome/", "Chrome"),
        ("CriOS/", "Chrome"),
        ("Safari/", "Safari"),
    ]);
    let system = find(&[
        ("Android", "Android"),
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Windows", "Windows"),
        ("Macintosh", "macOS"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ]);
    match (browser, system) {
        (Some(browser), Some(system)) => format!("{browser} on {system}"),
        (Some(name), _) | (_, Some(name)) => name.into(),
        _ => "Unknown device".into(),
    }
}

pub(super) fn active(tx: &identity::Identity<'_>, id: i64, session: &str) -> Result<()> {
    if !tx.query_row("SELECT EXISTS(SELECT 1 FROM zidren_sessions WHERE token_hash=?1 AND user_id=?2 AND expires>unixepoch())",
        params![session,id], |row|row.get::<_,bool>(0))? {
        return Err(Error::Forbidden);
    }
    Ok(())
}

pub(super) fn list(ctx: &Context) -> Result<Vec<ActiveSession>> {
    let Some(user) = &ctx.user else {
        return Ok(Vec::new());
    };
    let mut statement = ctx.identity().prepare(
        "SELECT d.public_id, s.token_hash=?2 AS current_session, d.device,
                datetime(s.expires-?3,'unixepoch'), datetime(s.expires,'unixepoch')
         FROM zidren_sessions s JOIN zidren_session_devices d ON d.session=s.token_hash
         WHERE s.user_id=?1 AND s.expires>unixepoch()
         ORDER BY current_session DESC, s.expires DESC, d.public_id",
    )?;
    let rows = statement
        .query_map(params![user.id, digest(&ctx.token), LIFETIME], |row| {
            Ok(ActiveSession {
                id: row.get(0)?,
                current: row.get(1)?,
                device: row.get(2)?,
                signed_in_at: row.get(3)?,
                expires_at: row.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if !rows.first().is_some_and(|s| s.current) {
        return Err(Error::Forbidden);
    }
    Ok(rows)
}

pub(super) fn revoke(ctx: &mut Context, target: Option<&str>) -> Result<usize> {
    let user = ctx.require_user()?.id;
    let current = digest(&ctx.token);
    let tx = ctx
        .identity()
        .transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Another request may have revoked the caller after Context::start.
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM zidren_sessions
         WHERE user_id=?1 AND token_hash=?2 AND expires>unixepoch())",
        params![user, current],
        |row| row.get::<_, bool>(0),
    )? {
        return Err(Error::Forbidden);
    }
    let count = tx.execute(
        "DELETE FROM zidren_sessions WHERE user_id=?1 AND token_hash<>?2 AND expires>unixepoch()
         AND (?3 IS NULL OR token_hash=(SELECT session FROM zidren_session_devices WHERE public_id=?3))",
        params![user,current,target],
    )?;
    if target.is_some() && count != 1 {
        return Err(invalid("Session unavailable. Refresh your session list."));
    }
    tx.commit()?;
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrate_existing_sessions_and_recheck_caller_under_the_write_lock() {
        let file = tempfile::NamedTempFile::new().unwrap();
        let path = file.path();
        db::migrate(path, &[]).unwrap();
        let db = db::open(path).unwrap();
        db.execute(
            "INSERT INTO zidren_users VALUES(1,'user@example.org','')",
            [],
        )
        .unwrap();
        let tokens = [
            auth::random_token(),
            auth::random_token(),
            auth::random_token(),
        ];
        for token in &tokens {
            db.execute(
                "INSERT INTO zidren_sessions VALUES(?1,1,unixepoch()+600)",
                [digest(token)],
            )
            .unwrap();
        }
        db.execute(
            "UPDATE zidren_sessions SET expires=0 WHERE token_hash=?1",
            [digest(&tokens[2])],
        )
        .unwrap();
        db::migrate(path, &[]).unwrap();
        let context = |i: usize| {
            Context::start(
                db::open(path).unwrap(),
                Orm::test_pool(),
                Params::new(),
                Query::default(),
                Some(&tokens[i]),
                mail::Mailer::Off,
                Arc::from([]),
            )
            .unwrap()
        };
        let mut a = context(0);
        let mut b = context(1);
        let sessions = a.auth().list_sessions().unwrap();
        assert_eq!(sessions.len(), 2);
        assert!(sessions[0].current && !sessions[1].current);
        assert_eq!(sessions[0].device, "Unknown device");
        db::migrate(path, &[]).unwrap();
        assert_eq!(a.auth().list_sessions().unwrap()[0].id, sessions[0].id);
        assert!(matches!(
            a.auth_mut().revoke_session(&sessions[0].id),
            Err(Error::Invalid(_))
        ));
        a.auth_mut().revoke_session(&sessions[1].id).unwrap();
        assert!(matches!(
            b.auth_mut().revoke_other_sessions(),
            Err(Error::Forbidden)
        ));
        assert!(matches!(b.auth().list_sessions(), Err(Error::Forbidden)));
        assert_eq!(a.auth_mut().revoke_other_sessions().unwrap(), 0);
        assert_eq!(a.auth().list_sessions().unwrap().len(), 1);
    }
}
