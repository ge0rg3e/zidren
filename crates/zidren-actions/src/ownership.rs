//! A verified owner confirms a named administrator, who must then accept.
use super::identity::{Identity, Transaction};
use super::*;
use organizations::Role;
use rusqlite::params;

#[derive(Debug, Default, serde::Serialize)]
pub struct OwnershipTransfer {
    /// Empty when no transfer is visible, otherwise "confirm" or "offered".
    pub status: String,
    pub id: String,
    pub owner_email: String,
    pub recipient_email: String,
    pub expires_at: String,
}

// Use the same eligibility checks for reads, confirmation and acceptance.
// The session that initiated the transfer must remain live throughout.
pub(super) fn visible(db: &Identity<'_>, org: &str, viewer: i64) -> Result<OwnershipTransfer> {
    let transfer = db
        .query_row(
            "SELECT t.id, src.email, dst.email, datetime(t.expires,'unixepoch'),
                CASE WHEN t.code_hash IS NULL THEN 'offered' ELSE 'confirm' END
         FROM zidren_ownership_transfers t
         JOIN zidren_sessions s ON s.token_hash=t.session AND s.user_id=t.owner
         JOIN zidren_memberships o ON o.organization_id=t.organization_id AND o.user_id=t.owner
         JOIN zidren_memberships a ON a.organization_id=t.organization_id AND a.user_id=t.recipient
         JOIN zidren_users src ON src.id=t.owner
         JOIN zidren_users dst ON dst.id=t.recipient
         JOIN zidren_verified v ON v.user_id=src.id AND v.email=src.email
         JOIN zidren_verified w ON w.user_id=dst.id AND w.email=dst.email
         WHERE t.organization_id=?1 AND s.expires>unixepoch() AND t.expires>unixepoch()
           AND o.role='owner' AND a.role='admin'
           AND (t.owner=?2 OR (t.recipient=?2 AND t.code_hash IS NULL))",
            params![org, viewer],
            |r| {
                Ok(OwnershipTransfer {
                    id: r.get(0)?,
                    owner_email: r.get(1)?,
                    recipient_email: r.get(2)?,
                    expires_at: r.get(3)?,
                    status: r.get(4)?,
                })
            },
        )
        .optional()?;
    Ok(transfer.unwrap_or_default())
}

fn pending(tx: &Transaction<'_>, org: &str, viewer: i64, id: &str) -> Result<OwnershipTransfer> {
    let transfer = visible(tx, org, viewer)?;
    if id.is_empty() || transfer.id != id {
        return Err(Error::Forbidden);
    }
    Ok(transfer)
}

impl AuthMut<'_> {
    /// Send a one-time challenge to the owner's verified address.
    pub fn request_ownership_transfer(&mut self, org: &str, member: i64) -> Result<()> {
        let owner = self.0.require_user()?.id;
        if !self.0.mail_enabled() {
            return Err(invalid("Email delivery is disabled."));
        }
        self.0.limit(&format!("ownership-request:{owner}"))?;
        let mailer = self.0.mailer.clone();
        let session = digest(&self.0.token);
        self.0.with_organization(org, Role::Owner, |tx, current| {
            let (email, recipient): (String, String) = tx.query_row(
                "SELECT src.email,dst.email FROM zidren_memberships m
                 JOIN zidren_users dst ON dst.id=m.user_id
                 JOIN zidren_users src ON src.id=?3
                 JOIN zidren_verified v ON v.user_id=src.id AND v.email=src.email
                 JOIN zidren_verified w ON w.user_id=dst.id AND w.email=dst.email
                 WHERE m.organization_id=?1 AND m.user_id=?2 AND m.role='admin'",
                params![org, member, owner], |r|Ok((r.get(0)?, r.get(1)?)),
            ).optional()?.ok_or_else(||invalid("Choose an administrator. Both email addresses must be verified."))?;
            if !visible(tx, org, owner)?.id.is_empty() {
                return Err(invalid("Cancel the pending transfer before starting another."));
            }
            let code = auth::random_token()[..32].to_owned();
            tx.execute(
                "INSERT OR REPLACE INTO zidren_ownership_transfers
                 (organization_id,id,owner,recipient,session,code_hash,expires)
                 VALUES(?1,lower(hex(randomblob(16))),?2,?3,?4,?5,unixepoch()+900)",
                params![org, owner, member, session, digest(&code)],
            )?;
            audit::record(tx, org, owner, "ownership.requested", &recipient)?;
            mailer.send(mail::Mail {
                to: email.parse().map_err(|_| invalid("Invalid owner email."))?,
                subject: "Confirm organization ownership transfer",
                code,
                intro: Some(format!(
                    "You requested a transfer of \"{}\" to {recipient}. Only enter this code if you want this administrator to become the owner. You will become an admin when they accept. Never share the code.",
                    current.name
                )),
            }).map_err(|_|invalid("Could not send confirmation. Try again later."))
        })
    }

    pub fn confirm_ownership_transfer(
        &mut self,
        org: &str,
        id: &str,
        code: &str,
        factor_code: &str,
    ) -> Result<()> {
        let owner = self.0.require_user()?.id;
        let session = digest(&self.0.token);
        let key = self.0.factor_key.clone();
        self.0.limit(&format!("ownership-confirm:{owner}"))?;
        self.0.with_organization(org, Role::Owner, |tx, _| {
            let transfer = pending(tx, org, owner, id)?;
            if tx.execute(
                "UPDATE zidren_ownership_transfers SET code_hash=NULL
                 WHERE organization_id=?1 AND id=?2 AND session=?3 AND code_hash=?4",
                params![org, id, session, digest(code.trim())],
            )? != 1
            {
                return Err(invalid(
                    "Use the transfer code in the session that requested it.",
                ));
            }
            two_factor::check_login(tx, owner, key.as_deref(), factor_code)?;
            audit::record(
                tx,
                org,
                owner,
                "ownership.offered",
                &transfer.recipient_email,
            )?;
            Ok(())
        })
    }

    pub fn accept_ownership_transfer(
        &mut self,
        org: &str,
        id: &str,
        factor_code: &str,
    ) -> Result<()> {
        let member = self.0.require_user()?.id;
        let key = self.0.factor_key.clone();
        self.0.limit(&format!("ownership-accept:{member}"))?;
        self.0.with_organization(org, Role::Admin, |tx, current| {
            if current.role != Role::Admin {
                return Err(Error::Forbidden);
            }
            let transfer = pending(tx, org, member, id)?;
            two_factor::check_login(tx, member, key.as_deref(), factor_code)?;
            let owner: i64 = tx.query_row(
                "DELETE FROM zidren_ownership_transfers
                 WHERE organization_id=?1 AND id=?2 AND recipient=?3 AND code_hash IS NULL RETURNING owner",
                params![org, id, member], |r| r.get(0),
            ).optional()?.ok_or(Error::Forbidden)?;
            // Demote first to satisfy the unique owner index. Both role changes
            // and the consumed offer roll back together on any failure.
            if tx.execute(
                "UPDATE zidren_memberships SET role='admin' WHERE organization_id=?1 AND user_id=?2 AND role='owner'",
                params![org, owner],
            )? != 1 || tx.execute(
                "UPDATE zidren_memberships SET role='owner' WHERE organization_id=?1 AND user_id=?2 AND role='admin'",
                params![org, member],
            )? != 1 {
                return Err(Error::Forbidden);
            }
            audit::record(tx, org, member, "ownership.transferred", &transfer.owner_email)?;
            Ok(())
        })?;
        self.0.organization_changed = true;
        Ok(())
    }

    pub fn cancel_ownership_transfer(&mut self, org: &str, id: &str) -> Result<()> {
        self.end_transfer(org, id, Role::Owner)
    }

    pub fn decline_ownership_transfer(&mut self, org: &str, id: &str) -> Result<()> {
        self.end_transfer(org, id, Role::Admin)
    }

    fn end_transfer(&mut self, org: &str, id: &str, role: Role) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(org, role, |tx, current| {
            if current.role != role {
                return Err(Error::Forbidden);
            }
            let transfer = pending(tx, org, actor, id)?;
            tx.execute(
                "DELETE FROM zidren_ownership_transfers WHERE organization_id=?1 AND id=?2",
                params![org, id],
            )?;
            if role == Role::Owner {
                audit::record(
                    tx,
                    org,
                    actor,
                    "ownership.cancelled",
                    &transfer.recipient_email,
                )?;
            } else {
                audit::record(tx, org, actor, "ownership.declined", &transfer.owner_email)?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn transfer_is_atomic_and_bound_to_the_initiating_session() {
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let (sender, inbox) = std::sync::mpsc::sync_channel(1);
        let start = || {
            Context::start(
                db::open(file.path()).unwrap(),
                Orm::test_pool(),
                Params::new(),
                Query::default(),
                None,
                mail::Mailer::Capture(sender.clone()),
                Arc::from([]),
            )
            .unwrap()
        };
        let mut owner = start();
        let mut recipient = start();
        let mut other = start();
        let email = "owner@example.invalid";
        let password = "test passphrase";
        owner.register(email, password).unwrap();
        other.login(email, password).unwrap();
        recipient
            .register("admin@example.invalid", password)
            .unwrap();
        let admin = recipient.require_user().unwrap().id;
        let org = owner.auth_mut().create_organization("North").unwrap();
        owner
            .db
            .execute(
                "INSERT INTO zidren_memberships VALUES(?1,?2,'admin')",
                params![org, admin],
            )
            .unwrap();
        owner
            .db
            .execute(
                "INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users",
                [],
            )
            .unwrap();
        recipient.auth_mut().switch_organization(&org).unwrap();
        other.auth_mut().switch_organization(&org).unwrap();
        let read = |ctx: &Context| {
            ctx.auth()
                .organization_directory()
                .unwrap()
                .unwrap()
                .transfer
        };
        let offer = |owner: &mut Context, recipient: &Context| {
            owner
                .auth_mut()
                .request_ownership_transfer(&org, admin)
                .unwrap();
            let mail = inbox.try_recv().unwrap();
            assert_eq!(mail.to.to_string(), email);
            let transfer = read(owner);
            assert_eq!(transfer.status, "confirm");
            assert!(read(recipient).id.is_empty());
            owner
                .auth_mut()
                .confirm_ownership_transfer(&org, &transfer.id, &mail.code, "")
                .unwrap();
            assert_eq!(read(recipient).status, "offered");
            transfer.id
        };
        let stale = offer(&mut owner, &recipient);
        other.auth_mut().revoke_other_sessions().unwrap();
        assert!(read(&recipient).id.is_empty());
        assert!(matches!(
            recipient
                .auth_mut()
                .accept_ownership_transfer(&org, &stale, ""),
            Err(Error::Forbidden)
        ));

        let id = offer(&mut other, &recipient);
        // A failure after both role updates must restore both roles and the offer.
        recipient
            .db
            .execute_batch(
                "CREATE TEMP TRIGGER fail_log BEFORE INSERT ON zidren_audit_log
             BEGIN SELECT RAISE(ABORT, 'log unavailable'); END;",
            )
            .unwrap();
        assert!(matches!(
            recipient
                .auth_mut()
                .accept_ownership_transfer(&org, &id, ""),
            Err(Error::Internal(_))
        ));
        assert_eq!(read(&recipient).id, id);
        assert_eq!(
            other.auth().active_organization().unwrap().unwrap().role,
            Role::Owner
        );
        assert_eq!(
            recipient
                .auth()
                .active_organization()
                .unwrap()
                .unwrap()
                .role,
            Role::Admin
        );
        recipient.db.execute_batch("DROP TRIGGER fail_log").unwrap();
        recipient
            .auth_mut()
            .accept_ownership_transfer(&org, &id, "")
            .unwrap();
        assert_eq!(
            other.auth().active_organization().unwrap().unwrap().role,
            Role::Admin
        );
        assert_eq!(
            recipient
                .auth()
                .active_organization()
                .unwrap()
                .unwrap()
                .role,
            Role::Owner
        );
        assert!(read(&recipient).id.is_empty());
        assert!(matches!(
            recipient
                .auth_mut()
                .accept_ownership_transfer(&org, &id, ""),
            Err(Error::Forbidden)
        ));
    }
}
