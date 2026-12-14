//! Security events for organization administrators.
use super::identity::{Identity, Transaction};
use super::*;
use rusqlite::params;

#[derive(Debug, serde::Serialize)]
pub struct Event {
    pub id: i64,
    pub action: String,
    pub category: &'static str,
    pub actor: String,
    pub target: String,
    pub created_at: String,
}

pub(super) fn record(
    tx: &Transaction<'_>,
    organization: &str,
    actor: i64,
    action: &'static str,
    target: &str,
) -> rusqlite::Result<()> {
    // The writer holds the identity write lock. Sequence numbers are local to
    // each organization so gaps cannot reveal other organizations' activity.
    tx.execute(
        "INSERT INTO zidren_audit_log(organization_id,id,actor_email,action,target,created)
         VALUES(?1,(SELECT coalesce(max(id),0)+1 FROM zidren_audit_log WHERE organization_id=?1),
                (SELECT email FROM zidren_users WHERE id=?2),?3,?4,unixepoch())",
        params![organization, actor, action, target],
    )?;
    Ok(())
}

pub(super) fn list(
    db: &Identity<'_>,
    current: Option<&organizations::Organization>,
) -> Result<Vec<Event>> {
    let Some(org) = current.filter(|o| o.role >= organizations::Role::Admin) else {
        return Ok(Vec::new());
    };
    let mut statement = db.prepare(
        "SELECT id,action,actor_email,target,datetime(created,'unixepoch')
         FROM zidren_audit_log WHERE organization_id=?1
         ORDER BY id DESC LIMIT 100",
    )?;
    let rows = statement.query_map([&org.id], |row| {
        let action: String = row.get(1)?;
        let category = match action.split_once('.') {
            Some(("team", _)) => "teams",
            Some(("member" | "invitation", _)) => "people",
            _ => "organization",
        };
        Ok(Event {
            id: row.get(0)?,
            action,
            category,
            actor: row.get(2)?,
            target: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn audit_is_scoped_bounded_and_atomic() {
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let mut ctx = Context::start(
            db::open(file.path()).unwrap(),
            Orm::test_pool(),
            Params::new(),
            Query::default(),
            None,
            mail::Mailer::Off,
            Arc::from([]),
        )
        .unwrap();
        assert!(ctx.auth().organization_audit_log().unwrap().is_empty());
        ctx.register("owner@example.invalid", "original passphrase")
            .unwrap();
        let actor = ctx.require_user().unwrap().id;
        let first = ctx.auth_mut().create_organization("First").unwrap();
        let second = ctx.auth_mut().create_organization("Second").unwrap();
        let events = ctx.auth().organization_audit_log().unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, 1);
        assert_eq!(events[0].target, "Second");
        assert_eq!(events[0].category, "organization");
        ctx.db
            .execute_batch(
                "CREATE TEMP TRIGGER fail_log BEFORE INSERT ON zidren_audit_log
             BEGIN SELECT RAISE(ABORT, 'log unavailable'); END;",
            )
            .unwrap();
        assert!(ctx.auth_mut().create_team(&second, "Rollback").is_err());
        assert!(
            ctx.auth()
                .organization_directory()
                .unwrap()
                .unwrap()
                .teams
                .is_empty()
        );
        ctx.db.execute_batch("DROP TRIGGER fail_log").unwrap();

        ctx.db.execute("INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users WHERE id=?1", [actor]).unwrap();
        let (sender, inbox) = std::sync::mpsc::sync_channel(1);
        ctx.mailer = mail::Mailer::Capture(sender);
        let address = "invitee@example.invalid";
        ctx.auth_mut().invite_member(&second, address).unwrap();
        let invite = ctx
            .auth()
            .organization_directory()
            .unwrap()
            .unwrap()
            .invitations
            .remove(0);
        // The queue is full. A failed replacement must keep the original code valid.
        assert!(matches!(
            ctx.auth_mut().resend_invitation(&second, &invite.id),
            Err(Error::Invalid(_))
        ));
        assert!(matches!(
            ctx.auth_mut().invite_member(&second, address),
            Err(Error::Invalid(_))
        ));
        let original = inbox.try_recv().unwrap();
        let stored: String = ctx
            .db
            .query_row("SELECT code_hash FROM zidren_invitations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stored, digest(&original.code));
        let events = ctx.auth().organization_audit_log().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].category, "people");
        assert_eq!(events[0].target, address);
        ctx.auth_mut()
            .resend_invitation(&second, &invite.id)
            .unwrap();
        let replacement = inbox.try_recv().unwrap();
        assert_ne!(replacement.code, original.code);
        assert_eq!(replacement.to.to_string(), address);
        assert!(matches!(
            ctx.auth_mut().resend_invitation(&second, &invite.id),
            Err(Error::Invalid(_))
        ));
        assert!(inbox.try_recv().is_err());
        let events = ctx.auth().organization_audit_log().unwrap();
        assert_eq!(events.len(), 3);
        assert_eq!(events[0].action, "invitation.resent");
        assert_eq!(events[0].category, "people");
        assert_eq!(events[0].target, address);
        ctx.auth_mut().switch_organization(&first).unwrap();
        ctx.with_organization(&first, organizations::Role::Owner, |tx, org| {
            for i in 1..=101 {
                record(tx, &org.id, actor, "team.created", &format!("Team {i}"))?;
            }
            Ok(())
        })
        .unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let events = ctx.auth().organization_audit_log().unwrap();
        assert_eq!(events.len(), 100);
        assert_eq!(events[0].target, "Team 101");
        assert_eq!(events[99].target, "Team 2");
        assert!(events.windows(2).all(|pair| pair[0].id == pair[1].id + 1));
        ctx.db.execute("DELETE FROM zidren_sessions", []).unwrap();
        assert!(ctx.auth().organization_audit_log().unwrap().is_empty());
    }
}
