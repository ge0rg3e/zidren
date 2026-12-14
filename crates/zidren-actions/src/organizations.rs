//! Account memberships and session-scoped organization selection.
use super::identity::{Identity, Transaction};
use super::*;
use rusqlite::{TransactionBehavior, params};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Member,
    Admin,
    Owner,
}

fn role(value: &str) -> rusqlite::Result<Role> {
    match value {
        "member" => Ok(Role::Member),
        "admin" => Ok(Role::Admin),
        "owner" => Ok(Role::Owner),
        _ => Err(rusqlite::Error::InvalidQuery),
    }
}

#[derive(Serialize, Debug)]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub role: Role,
    pub active: bool,
}

#[derive(Serialize)]
pub struct Member {
    pub id: i64,
    pub email: String,
    pub role: Role,
}

#[derive(Serialize)]
pub struct Invitation {
    pub id: String,
    pub email: String,
    pub team_name: String,
    pub expires_at: String,
}

/// A recipient's invitation. The ID selects a row and never replaces proof of email ownership.
#[derive(Serialize, Debug)]
pub struct PendingInvitation {
    pub id: String,
    pub organization_name: String,
    pub team_name: String,
    pub sender_email: String,
    pub expires_at: String,
}

enum InvitationRequest<'a> {
    New {
        email: String,
        team: Option<&'a str>,
    },
    Resend(&'a str),
}

enum InvitationResponse<'a> {
    Code(&'a str),
    Accept(&'a str),
    Decline(&'a str),
}

#[derive(Serialize)]
pub struct Team {
    pub id: String,
    pub name: String,
    pub members: Vec<User>,
}

#[derive(Serialize)]
pub struct Directory {
    #[serde(flatten)]
    pub organization: Organization,
    pub members: Vec<Member>,
    pub invitations: Vec<Invitation>,
    pub teams: Vec<Team>,
    pub transfer: OwnershipTransfer,
}

fn label(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 || name.chars().any(char::is_control) {
        return Err(invalid("Enter a name of up to 80 characters."));
    }
    Ok(name)
}

// Never authorize a write from a cached template or a client-supplied role.
fn account(db: &Identity<'_>, session: &str, user: i64) -> Result<()> {
    sessions::active(db, user, session)?;
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM zidren_guests WHERE id=?1)",
        [user],
        |r| r.get::<_, bool>(0),
    )? {
        return Err(Error::Forbidden);
    }
    Ok(())
}

fn choose(tx: &Transaction<'_>, session: &str, user: i64, id: &str) -> Result<()> {
    if tx.execute(
        "INSERT OR REPLACE INTO zidren_active_organizations(session,organization_id,user_id)
         SELECT ?1,organization_id,user_id FROM zidren_memberships
         WHERE user_id=?2 AND organization_id=?3",
        params![session, user, id],
    )? != 1
    {
        return Err(Error::Forbidden);
    }
    Ok(())
}

fn organizations(db: &Identity<'_>, session: &str, user: i64) -> Result<Vec<Organization>> {
    let mut stmt = db.prepare(
        "SELECT o.id,o.name,m.role,a.session IS NOT NULL
         FROM zidren_memberships m JOIN zidren_organizations o ON o.id=m.organization_id
         JOIN zidren_sessions s ON s.token_hash=?1 AND s.user_id=m.user_id AND s.expires>unixepoch()
         LEFT JOIN zidren_active_organizations a ON a.session=s.token_hash
            AND a.organization_id=o.id AND a.user_id=m.user_id
         WHERE m.user_id=?2 ORDER BY o.name COLLATE NOCASE,o.id",
    )?;
    let rows = stmt.query_map(params![session, user], |r| {
        Ok(Organization {
            id: r.get(0)?,
            name: r.get(1)?,
            role: role(&r.get::<_, String>(2)?)?,
            active: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn directory(db: &Identity<'_>, current: Organization, viewer: i64) -> Result<Directory> {
    let id = &current.id;
    let mut members = db.prepare(
        "SELECT u.id,u.email,m.role FROM zidren_memberships m JOIN zidren_users u ON u.id=m.user_id
         WHERE m.organization_id=?1 ORDER BY u.email",
    )?;
    let members = members
        .query_map([id], |row| {
            Ok(Member {
                id: row.get(0)?,
                email: row.get(1)?,
                role: role(&row.get::<_, String>(2)?)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let invitations = if current.role >= Role::Admin {
        db.prepare(
            "SELECT i.id,i.email,datetime(i.expires,'unixepoch'),coalesce(t.name,'')
             FROM zidren_invitations i
             LEFT JOIN zidren_teams t ON t.organization_id=i.organization_id AND t.id=i.team_id
             WHERE i.organization_id=?1 AND i.expires>unixepoch() ORDER BY i.email",
        )?
        .query_map([id], |row| {
            Ok(Invitation {
                id: row.get(0)?,
                email: row.get(1)?,
                expires_at: row.get(2)?,
                team_name: row.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?
    } else {
        Vec::new()
    };
    let mut stmt = db.prepare(
        "SELECT t.id,t.name,u.id,u.email FROM zidren_teams t
         LEFT JOIN zidren_team_members m ON m.team_id=t.id AND m.organization_id=t.organization_id
         LEFT JOIN zidren_users u ON u.id=m.user_id WHERE t.organization_id=?1
         ORDER BY t.name,t.id,u.email",
    )?;
    let rows = stmt.query_map([id], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<i64>>(2)?,
            row.get::<_, Option<String>>(3)?,
        ))
    })?;
    let mut teams: Vec<Team> = vec![];
    for row in rows {
        let (team_id, team_name, member, email) = row?;
        if teams.last().is_none_or(|t| t.id != team_id) {
            teams.push(Team {
                id: team_id,
                name: team_name,
                members: vec![],
            });
        }
        if let (Some(id), Some(email)) = (member, email) {
            teams.last_mut().unwrap().members.push(User { id, email });
        }
    }
    Ok(Directory {
        transfer: ownership::visible(db, id, viewer)?,
        organization: current,
        members,
        invitations,
        teams,
    })
}

fn current_organization(
    db: &Identity<'_>,
    session: &str,
    user: i64,
) -> Result<Option<Organization>> {
    db.query_row(
        "SELECT o.id,o.name,m.role FROM zidren_active_organizations a
         JOIN zidren_sessions s ON s.token_hash=a.session AND s.user_id=a.user_id
         JOIN zidren_memberships m ON m.organization_id=a.organization_id AND m.user_id=a.user_id
         JOIN zidren_organizations o ON o.id=a.organization_id
         WHERE a.session=?1 AND a.user_id=?2 AND s.expires>unixepoch()",
        params![session, user],
        |r| {
            Ok(Organization {
                id: r.get(0)?,
                name: r.get(1)?,
                role: role(&r.get::<_, String>(2)?)?,
                active: true,
            })
        },
    )
    .optional()
    .map_err(Error::from)
}

impl Auth<'_> {
    /// Live invitations for this session's verified email, across organizations.
    pub fn pending_invitations(&self) -> Result<Vec<PendingInvitation>> {
        let Some(user) = &self.0.user else {
            return Ok(vec![]);
        };
        let mut statement = self.0.identity().prepare(
            "SELECT i.id,o.name,sender.email,datetime(i.expires,'unixepoch'),coalesce(t.name,'')
             FROM zidren_sessions s
             JOIN zidren_users u ON u.id=s.user_id
             JOIN zidren_verified v ON v.user_id=u.id AND v.email=u.email
             JOIN zidren_invitations i ON i.email=u.email
             JOIN zidren_organizations o ON o.id=i.organization_id
             JOIN zidren_memberships m ON m.organization_id=i.organization_id AND m.user_id=i.sender
             JOIN zidren_users sender ON sender.id=m.user_id
             LEFT JOIN zidren_teams t ON t.organization_id=i.organization_id AND t.id=i.team_id
             WHERE s.token_hash=?1 AND u.id=?2 AND s.expires>unixepoch()
               AND (i.team_id IS NULL OR t.id IS NOT NULL)
               AND NOT EXISTS(SELECT 1 FROM zidren_guests WHERE id=u.id)
               AND i.expires>unixepoch() AND m.role IN ('owner','admin')
             ORDER BY i.expires,i.id",
        )?;
        let rows = statement.query_map(params![digest(&self.0.token), user.id], |r| {
            Ok(PendingInvitation {
                id: r.get(0)?,
                organization_name: r.get(1)?,
                sender_email: r.get(2)?,
                expires_at: r.get(3)?,
                team_name: r.get(4)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn list_organizations(&self) -> Result<Vec<Organization>> {
        let Some(user) = &self.0.user else {
            return Ok(vec![]);
        };
        organizations(&self.0.identity(), &digest(&self.0.token), user.id)
    }

    pub fn active_organization(&self) -> Result<Option<Organization>> {
        let Some(user) = &self.0.user else {
            return Ok(None);
        };
        current_organization(&self.0.identity(), &digest(&self.0.token), user.id)
    }

    pub fn organization_directory(&self) -> Result<Option<Directory>> {
        let tx = self.0.identity().unchecked_transaction()?;
        let result = self
            .active_organization()?
            .map(|o| directory(&tx, o, self.0.require_user()?.id))
            .transpose()?;
        tx.commit()?;
        Ok(result)
    }

    /// The latest 100 events for the active organization, newest first.
    /// Only owners and admins receive entries.
    pub fn organization_audit_log(&self) -> Result<Vec<AuditEvent>> {
        let tx = self.0.identity().unchecked_transaction()?;
        let events = audit::list(&tx, self.active_organization()?.as_ref())?;
        tx.commit()?;
        Ok(events)
    }
}

pub(super) fn render(
    ctx: &Context,
    public: &mut Data,
    details: bool,
    include_audit: bool,
) -> Result<()> {
    let tx = ctx.identity().unchecked_transaction()?;
    let list = ctx.auth().list_organizations()?;
    public["organizations"] = json!(list);
    let current = list.into_iter().find(|o| o.active);
    public["has_organization"] = json!(current.is_some());
    if include_audit {
        public["organization_audit_log"] = json!(audit::list(&tx, current.as_ref())?);
    }
    if details {
        public["organization"] = json!(
            current
                .map(|org| directory(&tx, org, ctx.require_user()?.id))
                .transpose()?
        );
    }
    tx.commit()?;
    Ok(())
}

impl Context {
    /// Check the live session, expected selection and minimum role under the
    /// same identity write lock as the application operation.
    pub fn with_organization<T>(
        &mut self,
        expected: &str,
        minimum: Role,
        op: impl FnOnce(&Transaction<'_>, &Organization) -> Result<T>,
    ) -> Result<T> {
        let user = self.require_user()?.id;
        let session = digest(&self.token);
        let tx = self
            .identity()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        account(&tx, &session, user)?;
        let current = current_organization(&tx, &session, user)?
            .filter(|o| o.id == expected && o.role >= minimum)
            .ok_or(Error::Forbidden)?;
        let result = op(&tx, &current)?;
        tx.commit()?;
        Ok(result)
    }
}

impl AuthMut<'_> {
    pub fn create_organization(&mut self, name: &str) -> Result<String> {
        let name = label(name)?;
        let user = self.0.require_user()?.id;
        self.0.limit(&format!("org-create:{user}"))?;
        let session = digest(&self.0.token);
        let tx = self
            .0
            .identity()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        account(&tx, &session, user)?;
        let id = auth::random_token()[..32].to_string();
        tx.execute(
            "INSERT INTO zidren_organizations(id,name) VALUES(?1,?2)",
            params![id, name],
        )?;
        tx.execute(
            "INSERT INTO zidren_memberships(organization_id,user_id,role) VALUES(?1,?2,'owner')",
            params![id, user],
        )?;
        audit::record(&tx, &id, user, "organization.created", name)?;
        choose(&tx, &session, user, &id)?;
        tx.commit()?;
        self.0.organization_changed = true;
        Ok(id)
    }

    /// Change the active organization's display name without changing its ID.
    pub fn rename_organization(&mut self, id: &str, name: &str) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Owner, |tx, org| {
            let name = label(name)?;
            if org.name == name {
                return Ok(());
            }
            // Both emails identify the organization by the name at issue time.
            if !ownership::visible(tx, id, actor)?.id.is_empty() {
                return Err(invalid(
                    "Finish or cancel the ownership transfer before renaming.",
                ));
            }
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_invitations
                 WHERE organization_id=?1 AND expires>unixepoch())",
                [id],
                |row| row.get::<_, bool>(0),
            )? {
                return Err(invalid(
                    "Revoke pending invitations or wait for them to expire before renaming.",
                ));
            }
            one(tx.execute(
                "UPDATE zidren_organizations SET name=?1 WHERE id=?2",
                params![name, id],
            )?)?;
            audit::record(
                tx,
                id,
                actor,
                "organization.renamed",
                &format!("{} → {name}", org.name),
            )?;
            Ok(())
        })
    }

    pub fn switch_organization(&mut self, id: &str) -> Result<()> {
        let user = self.0.require_user()?.id;
        let session = digest(&self.0.token);
        let tx = self
            .0
            .identity()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        account(&tx, &session, user)?;
        choose(&tx, &session, user, id)?;
        tx.commit()?;
        self.0.organization_changed = true;
        Ok(())
    }

    pub fn invite_member(&mut self, id: &str, email: &str) -> Result<()> {
        self.send_invitation(
            id,
            InvitationRequest::New {
                email: auth::normalize(email)?,
                team: None,
            },
        )
    }

    /// Invite a new organization member and add them to this team on acceptance.
    pub fn invite_to_team(&mut self, id: &str, team: &str, email: &str) -> Result<()> {
        self.send_invitation(
            id,
            InvitationRequest::New {
                email: auth::normalize(email)?,
                team: Some(team),
            },
        )
    }

    /// Replace a live invitation with a fresh ID and code for the same recipient and team.
    pub fn resend_invitation(&mut self, id: &str, invitation_id: &str) -> Result<()> {
        self.send_invitation(id, InvitationRequest::Resend(invitation_id))
    }

    fn send_invitation(&mut self, id: &str, request: InvitationRequest<'_>) -> Result<()> {
        let user = self.0.require_user()?.clone();
        if !self.0.mail_enabled() {
            return Err(invalid("Email delivery is disabled."));
        }
        if !self.0.email_verified()? {
            return Err(invalid("Verify your email before inviting members."));
        }
        self.0.limit(&format!("org-invite:{}", user.id))?;
        let code = auth::random_token()[..32].to_owned();
        let hash = digest(&code);
        let mailer = self.0.mailer.clone();
        self.0.with_organization(id, Role::Admin, |tx, org| {
            // Claim the exact invitation under the write lock so a stale form cannot
            // revive a revoked, accepted or superseded invitation.
            let (email, team, event) = match request {
                InvitationRequest::New { email, team } => (email, team.map(str::to_owned), "member.invited"),
                InvitationRequest::Resend(invite) => {
                    let (email, team): (String, Option<String>) = tx.query_row(
                        "DELETE FROM zidren_invitations
                         WHERE organization_id=?1 AND id=?2 AND expires>unixepoch()
                         RETURNING email,team_id",
                        params![id, invite], |r| Ok((r.get(0)?, r.get(1)?)),
                    ).optional()?.ok_or_else(|| invalid("This invitation is no longer pending."))?;
                    (email, team, "invitation.resent")
                }
            };
            let to = email.parse().map_err(|_| invalid("Enter a valid email address."))?;
            let (target, destination) = if let Some(team) = team.as_deref() {
                let name = team_name(tx, id, team)?;
                (format!("{email} ({name})"), format!(" and the team \"{name}\""))
            } else {
                (email.clone(), String::new())
            };
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_memberships m
                JOIN zidren_users u ON u.id=m.user_id
                WHERE m.organization_id=?1 AND u.email=?2)",
                params![id, email], |r| r.get::<_, bool>(0),
            )? {
                return Err(invalid("That address is already a member."));
            }
            tx.execute("DELETE FROM zidren_invitations WHERE expires<=unixepoch()", [])?;
            tx.execute(
                "INSERT INTO zidren_invitations(id,organization_id,sender,email,code_hash,expires,team_id)
                VALUES(lower(hex(randomblob(16))),?1,?2,?3,?4,unixepoch()+900,?5)
                ON CONFLICT(organization_id,email) DO UPDATE SET id=excluded.id,sender=excluded.sender,
                code_hash=excluded.code_hash,expires=excluded.expires,team_id=excluded.team_id",
                params![id, user.id, email, hash, team],
            )?;
            audit::record(tx, id, user.id, event, &target)?;
            // A failed enqueue rolls back the invitation and its event together,
            // including any previous invitation that this one would replace.
            mailer.send(mail::Mail {
                to,
                subject: "Organization invitation",
                code,
                intro: Some(format!(
                    "{} invited you to join \"{}\"{destination} as a member. Sign in with the invited address to accept.",
                    user.email, org.name
                )),
            }).map_err(|_| invalid("Could not send invitation. Try again later."))
        })
    }

    pub fn accept_invitation(&mut self, code: &str) -> Result<String> {
        self.respond_to_invitation(InvitationResponse::Code(code))
    }

    /// Join from the verified recipient's inbox and select the organization.
    pub fn accept_pending_invitation(&mut self, invitation_id: &str) -> Result<String> {
        self.respond_to_invitation(InvitationResponse::Accept(invitation_id))
    }

    /// Invalidate the invitation and its emailed code without switching organizations.
    pub fn decline_invitation(&mut self, invitation_id: &str) -> Result<()> {
        self.respond_to_invitation(InvitationResponse::Decline(invitation_id))?;
        Ok(())
    }

    fn respond_to_invitation(&mut self, response: InvitationResponse<'_>) -> Result<String> {
        let user = self.0.require_user()?.clone();
        let session = digest(&self.0.token);
        let (hash, invitation_id) = match response {
            InvitationResponse::Code(code) => {
                self.0.limit(&format!("org-accept:{}", user.id))?;
                (Some(digest(code.trim())), None)
            }
            InvitationResponse::Accept(id) | InvitationResponse::Decline(id) => (None, Some(id)),
        };
        let tx = self
            .0
            .identity()
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        account(&tx, &session, user.id)?;
        let (id, team): (String, Option<String>) = tx.query_row(
            "DELETE FROM zidren_invitations
            WHERE email=?1 AND expires>unixepoch()
              AND (team_id IS NULL OR EXISTS(SELECT 1 FROM zidren_teams t
                  WHERE t.organization_id=zidren_invitations.organization_id AND t.id=zidren_invitations.team_id))
              AND (code_hash=?2 OR (id=?3 AND EXISTS(
                  SELECT 1 FROM zidren_verified v JOIN zidren_users u ON u.id=v.user_id
                  WHERE v.user_id=?4 AND v.email=u.email AND u.email=?1)))
              AND EXISTS(SELECT 1 FROM zidren_memberships m WHERE m.organization_id=zidren_invitations.organization_id
                  AND m.user_id=zidren_invitations.sender AND m.role IN ('owner','admin'))
            RETURNING organization_id,team_id",
            params![user.email, hash, invitation_id, user.id], |r| Ok((r.get(0)?, r.get(1)?)),
        )
            .optional()?.ok_or_else(|| invalid("Invalid or expired invitation for this email."))?;
        if matches!(response, InvitationResponse::Decline(_)) {
            audit::record(&tx, &id, user.id, "invitation.declined", &user.email)?;
            tx.commit()?;
            return Ok(id);
        }
        tx.execute(
            "INSERT INTO zidren_memberships(organization_id,user_id,role)
            VALUES(?1,?2,'member') ON CONFLICT DO NOTHING",
            params![id, user.id],
        )?;
        audit::record(&tx, &id, user.id, "member.joined", &user.email)?;
        // Only the stored invitation selects the team, never the recipient's form.
        if let Some(team) = team {
            insert_team_member(&tx, &id, &team, user.id, user.id)?;
        }
        choose(&tx, &session, user.id, &id)?;
        tx.commit()?;
        self.0.organization_changed = true;
        Ok(id)
    }

    pub fn revoke_invitation(&mut self, id: &str, invite: &str) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            let target: String = tx
                .query_row(
                    "DELETE FROM zidren_invitations WHERE organization_id=?1 AND id=?2 RETURNING email",
                    params![id, invite],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or(Error::Forbidden)?;
            audit::record(tx, id, actor, "invitation.revoked", &target)?;
            Ok(())
        })
    }

    pub fn change_member_role(&mut self, id: &str, member: i64, next: Role) -> Result<()> {
        let value = match next {
            Role::Admin => "admin",
            Role::Member => "member",
            Role::Owner => return Err(Error::Forbidden),
        };
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Owner, |tx, _| {
            let (target, previous): (String, String) = tx
                .query_row(
                    "SELECT u.email,m.role FROM zidren_memberships m JOIN zidren_users u ON u.id=m.user_id
                     WHERE m.organization_id=?1 AND m.user_id=?2 AND m.role<>'owner'",
                    params![id, member],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?
                .ok_or(Error::Forbidden)?;
            if previous == value {
                return Ok(());
            }
            one(tx.execute(
                "UPDATE zidren_memberships SET role=?1
                 WHERE organization_id=?2 AND user_id=?3 AND role<>'owner'",
                params![value, id, member],
            )?)?;
            if next == Role::Member {
                tx.execute(
                    "DELETE FROM zidren_ownership_transfers WHERE organization_id=?1 AND recipient=?2",
                    params![id, member],
                )?;
                tx.execute(
                    "DELETE FROM zidren_invitations WHERE organization_id=?1 AND sender=?2",
                    params![id, member],
                )?;
            }
            audit::record(
                tx,
                id,
                actor,
                "member.role_changed",
                &format!("{target} ({previous} to {value})"),
            )?;
            Ok(())
        })
    }

    pub fn remove_member(&mut self, id: &str, member: i64) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, org| {
            let target: String = tx
                .query_row(
                    "SELECT u.email FROM zidren_memberships m JOIN zidren_users u ON u.id=m.user_id
                     WHERE m.organization_id=?1 AND m.user_id=?2",
                    params![id, member],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or(Error::Forbidden)?;
            one(tx.execute(
                "DELETE FROM zidren_memberships WHERE organization_id=?1 AND user_id=?2
                AND (role='member' OR (role='admin' AND ?3))",
                params![id, member, org.role == Role::Owner],
            )?)?;
            audit::record(tx, id, actor, "member.removed", &target)?;
            Ok(())
        })
    }

    pub fn leave_organization(&mut self, id: &str) -> Result<()> {
        let actor = self.0.require_user()?.clone();
        self.0.with_organization(id, Role::Member, |tx, _| {
            one(tx.execute(
                "DELETE FROM zidren_memberships WHERE organization_id=?1 AND user_id=?2 AND role<>'owner'",
                params![id, actor.id],
            )?)?;
            audit::record(tx, id, actor.id, "member.left", &actor.email)?;
            Ok(())
        })?;
        self.0.organization_changed = true;
        Ok(())
    }

    pub fn create_team(&mut self, id: &str, name: &str) -> Result<String> {
        let name = label(name)?;
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            let team = auth::random_token()[..32].to_string();
            if tx.execute(
                "INSERT INTO zidren_teams(organization_id,id,name) VALUES(?1,?2,?3)
                ON CONFLICT(organization_id,name) DO NOTHING",
                params![id, team, name],
            )? != 1
            {
                return Err(invalid("Choose a different team name."));
            }
            audit::record(tx, id, actor, "team.created", name)?;
            Ok(team)
        })
    }

    /// Rename an existing team in the active organization, preserving its roster.
    pub fn rename_team(&mut self, id: &str, team: &str, name: &str) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            let previous = team_name(tx, id, team)?;
            let name = label(name)?;
            if previous == name {
                return Ok(());
            }
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_invitations
                 WHERE organization_id=?1 AND team_id=?2 AND expires>unixepoch())",
                params![id, team],
                |row| row.get::<_, bool>(0),
            )? {
                return Err(invalid(
                    "Resolve this team's pending invitations under Members before renaming.",
                ));
            }
            if tx.execute(
                "UPDATE OR IGNORE zidren_teams SET name=?1 WHERE organization_id=?2 AND id=?3",
                params![name, id, team],
            )? != 1
            {
                return Err(invalid("Choose a different team name."));
            }
            audit::record(
                tx,
                id,
                actor,
                "team.renamed",
                &format!("{previous} → {name}"),
            )?;
            Ok(())
        })
    }

    pub fn add_team_member(&mut self, id: &str, team: &str, member: i64) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM zidren_team_members
                  WHERE organization_id=?1 AND team_id=?2 AND user_id=?3)",
                params![id, team, member],
                |row| row.get::<_, bool>(0),
            )? {
                return Err(invalid("That member is already on this team."));
            }
            insert_team_member(tx, id, team, member, actor)
        })
    }

    pub fn remove_team_member(&mut self, id: &str, team: &str, member: i64) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            one(tx.execute(
                "DELETE FROM zidren_team_members
                 WHERE organization_id=?1 AND team_id=?2 AND user_id=?3",
                params![id, team, member],
            )?)?;
            let target = team_member_label(tx, id, team, member)?;
            audit::record(tx, id, actor, "team.member_removed", &target)?;
            Ok(())
        })
    }

    pub fn delete_team(&mut self, id: &str, team: &str) -> Result<()> {
        let actor = self.0.require_user()?.id;
        self.0.with_organization(id, Role::Admin, |tx, _| {
            let name: String = tx
                .query_row(
                    "DELETE FROM zidren_teams WHERE organization_id=?1 AND id=?2 RETURNING name",
                    params![id, team],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or(Error::Forbidden)?;
            tx.execute(
                "DELETE FROM zidren_invitations WHERE organization_id=?1 AND team_id=?2",
                params![id, team],
            )?;
            audit::record(tx, id, actor, "team.deleted", &name)?;
            Ok(())
        })
    }
}

fn team_name(tx: &Transaction<'_>, id: &str, team: &str) -> Result<String> {
    tx.query_row(
        "SELECT name FROM zidren_teams WHERE organization_id=?1 AND id=?2",
        params![id, team],
        |row| row.get(0),
    )
    .optional()?
    .ok_or(Error::Forbidden)
}

fn insert_team_member(
    tx: &Transaction<'_>,
    id: &str,
    team: &str,
    member: i64,
    actor: i64,
) -> Result<()> {
    one(tx.execute(
        "INSERT INTO zidren_team_members(organization_id,team_id,user_id)
         SELECT t.organization_id,t.id,m.user_id FROM zidren_teams t
         JOIN zidren_memberships m ON m.organization_id=t.organization_id
         WHERE t.organization_id=?1 AND t.id=?2 AND m.user_id=?3",
        params![id, team, member],
    )?)?;
    let target = team_member_label(tx, id, team, member)?;
    audit::record(tx, id, actor, "team.member_added", &target)?;
    Ok(())
}

fn team_member_label(tx: &Transaction<'_>, id: &str, team: &str, member: i64) -> Result<String> {
    let (email, name): (String, String) = tx.query_row(
        "SELECT u.email,t.name FROM zidren_teams t
         JOIN zidren_memberships m ON m.organization_id=t.organization_id
         JOIN zidren_users u ON u.id=m.user_id
         WHERE t.organization_id=?1 AND t.id=?2 AND m.user_id=?3",
        params![id, team, member],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(format!("{email} ({name})"))
}

fn one(rows: usize) -> Result<()> {
    if rows == 1 {
        Ok(())
    } else {
        Err(Error::Forbidden)
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Input {
    organization_id: String,
    transfer_id: String,
    factor_code: String,
    name: String,
    email: String,
    code: String,
    invitation_id: String,
    member_id: Option<i64>,
    role: Option<Role>,
    team_id: String,
}

pub(super) fn submit(ctx: &mut Context, action: &str, form: &Form) -> Result<()> {
    let input: Input = form.parse()?;
    let id = &input.organization_id;
    let team = &input.team_id;
    let member = || input.member_id.ok_or_else(|| invalid("Choose a member."));
    let mut auth = ctx.auth_mut();
    let message = match action {
        "auth.request_ownership_transfer" => {
            auth.request_ownership_transfer(id, member()?)?;
            "Check your email to confirm the new owner."
        }
        "auth.confirm_ownership_transfer" => {
            auth.confirm_ownership_transfer(
                id,
                &input.transfer_id,
                &input.code,
                &input.factor_code,
            )?;
            "Transfer offered. The administrator can now accept."
        }
        "auth.accept_ownership_transfer" => {
            auth.accept_ownership_transfer(id, &input.transfer_id, &input.factor_code)?;
            "Ownership transferred. You are now the owner."
        }
        "auth.cancel_ownership_transfer" => {
            auth.cancel_ownership_transfer(id, &input.transfer_id)?;
            "Ownership transfer cancelled."
        }
        "auth.decline_ownership_transfer" => {
            auth.decline_ownership_transfer(id, &input.transfer_id)?;
            "Ownership transfer declined."
        }
        "auth.create_organization" => {
            auth.create_organization(&input.name)?;
            "Organization created."
        }
        "auth.rename_organization" => {
            auth.rename_organization(id, &input.name)?;
            "Organization name saved."
        }
        "auth.switch_organization" => {
            auth.switch_organization(id)?;
            "Organization switched."
        }
        "auth.invite_member" => {
            if team.is_empty() {
                auth.invite_member(id, &input.email)?;
            } else {
                auth.invite_to_team(id, team, &input.email)?;
            }
            "Invitation sent."
        }
        "auth.resend_invitation" => {
            auth.resend_invitation(id, &input.invitation_id)?;
            "Invitation resent. The new code is valid for 15 minutes."
        }
        "auth.accept_invitation" => {
            auth.accept_invitation(&input.code)?;
            "Invitation accepted."
        }
        "auth.accept_pending_invitation" => {
            auth.accept_pending_invitation(&input.invitation_id)?;
            "Invitation accepted. You are now a member."
        }
        "auth.decline_invitation" => {
            auth.decline_invitation(&input.invitation_id)?;
            "Invitation declined."
        }
        "auth.revoke_invitation" => {
            auth.revoke_invitation(id, &input.invitation_id)?;
            "Invitation revoked."
        }
        "auth.change_member_role" => {
            auth.change_member_role(
                id,
                member()?,
                input.role.ok_or_else(|| invalid("Choose a role."))?,
            )?;
            "Role updated."
        }
        "auth.remove_member" => {
            auth.remove_member(id, member()?)?;
            "Member removed."
        }
        "auth.leave_organization" => {
            auth.leave_organization(id)?;
            "You left the organization."
        }
        "auth.create_team" => {
            auth.create_team(id, &input.name)?;
            "Team created."
        }
        "auth.rename_team" => {
            auth.rename_team(id, team, &input.name)?;
            "Team name saved."
        }
        "auth.add_team_member" => {
            auth.add_team_member(id, team, member()?)?;
            "Team member added."
        }
        "auth.remove_team_member" => {
            auth.remove_team_member(id, team, member()?)?;
            "Team member removed."
        }
        "auth.delete_team" => {
            auth.delete_team(id, team)?;
            "Team deleted."
        }
        _ => return Err(Error::Forbidden),
    };
    ctx.success(message);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn team_invitation_survives_migration_and_joins_atomically() {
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
        let email = "recipient@example.invalid";
        owner
            .register("owner@example.invalid", "original passphrase")
            .unwrap();
        recipient.register(email, "recipient passphrase").unwrap();
        owner
            .db
            .execute(
                "INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users",
                [],
            )
            .unwrap();
        let north = owner.auth_mut().create_organization("North").unwrap();
        let team = owner.auth_mut().create_team(&north, "Product").unwrap();
        owner.auth_mut().invite_member(&north, email).unwrap();
        let original = inbox.try_recv().unwrap();
        // Simulate an existing database with an outstanding organization-only code.
        owner
            .db
            .execute("ALTER TABLE zidren_invitations DROP COLUMN team_id", [])
            .unwrap();
        db::migrate(file.path(), &[]).unwrap();
        db::migrate(file.path(), &[]).unwrap();
        assert!(
            recipient.auth().pending_invitations().unwrap()[0]
                .team_name
                .is_empty()
        );
        let south = owner.auth_mut().create_organization("South").unwrap();
        assert!(matches!(
            owner.auth_mut().invite_to_team(&south, &team, email),
            Err(Error::Forbidden)
        ));
        assert!(inbox.try_recv().is_err());
        assert_eq!(
            recipient
                .auth_mut()
                .accept_invitation(&original.code)
                .unwrap(),
            north
        );
        recipient.auth_mut().leave_organization(&north).unwrap();
        owner.auth_mut().switch_organization(&north).unwrap();
        owner
            .auth_mut()
            .invite_to_team(&north, &team, email)
            .unwrap();
        let invitation = inbox.try_recv().unwrap();
        assert!(invitation.intro.unwrap().contains("Product"));
        assert_eq!(
            recipient.auth().pending_invitations().unwrap()[0].team_name,
            "Product"
        );
        assert!(matches!(
            owner.auth_mut().rename_team(&north, &team, "Other"),
            Err(Error::Invalid(_))
        ));
        recipient.db.execute_batch(
            "CREATE TEMP TRIGGER fail_add BEFORE INSERT ON zidren_audit_log
             WHEN NEW.action='team.member_added' BEGIN SELECT RAISE(ABORT, 'log unavailable'); END;",
        ).unwrap();
        assert!(matches!(
            recipient.auth_mut().accept_invitation(&invitation.code),
            Err(Error::Internal(_))
        ));
        assert!(recipient.auth().list_organizations().unwrap().is_empty());
        assert_eq!(recipient.auth().pending_invitations().unwrap().len(), 1);
        assert_eq!(
            owner.auth().organization_audit_log().unwrap()[0].action,
            "member.invited"
        );
        recipient.db.execute_batch("DROP TRIGGER fail_add").unwrap();
        assert_eq!(
            recipient
                .auth_mut()
                .accept_invitation(&invitation.code)
                .unwrap(),
            north
        );
        let dir = recipient.auth().organization_directory().unwrap().unwrap();
        assert_eq!(dir.organization.role, Role::Member);
        assert_eq!(dir.teams[0].members[0].email, email);
        let events = owner.auth().organization_audit_log().unwrap();
        assert_eq!(events[0].action, "team.member_added");
        assert_eq!(events[1].action, "member.joined");
    }

    #[tokio::test]
    async fn inbox_checks_live_access_and_consumes_an_invitation_only_on_commit() {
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
        let target = "recipient@example.invalid";
        owner
            .register("owner@example.invalid", "original passphrase")
            .unwrap();
        recipient.register(target, "recipient passphrase").unwrap();
        owner
            .db
            .execute(
                "INSERT INTO zidren_verified SELECT id,email,unixepoch() FROM zidren_users",
                [],
            )
            .unwrap();
        let org = owner.auth_mut().create_organization("North").unwrap();
        owner.auth_mut().invite_member(&org, target).unwrap();
        let mail = inbox.try_recv().unwrap();
        let invite = recipient
            .auth()
            .pending_invitations()
            .unwrap()
            .pop()
            .unwrap();
        assert_eq!(invite.organization_name, "North");
        assert_eq!(invite.sender_email, "owner@example.invalid");
        assert_ne!(invite.id, mail.code);
        assert!(owner.auth().pending_invitations().unwrap().is_empty());

        recipient
            .db
            .execute_batch(
                "CREATE TEMP TRIGGER fail_log BEFORE INSERT ON zidren_audit_log
             BEGIN SELECT RAISE(ABORT, 'log unavailable'); END;",
            )
            .unwrap();
        assert!(matches!(
            recipient.auth_mut().accept_pending_invitation(&invite.id),
            Err(Error::Internal(_))
        ));
        assert!(matches!(
            recipient.auth_mut().decline_invitation(&invite.id),
            Err(Error::Internal(_))
        ));
        recipient.db.execute_batch("DROP TRIGGER fail_log").unwrap();
        assert!(recipient.auth().list_organizations().unwrap().is_empty());
        assert_eq!(recipient.auth().pending_invitations().unwrap().len(), 1);
        let mut peer = start();
        peer.login(target, "recipient passphrase").unwrap();
        peer.auth_mut().revoke_other_sessions().unwrap();
        assert!(recipient.auth().pending_invitations().unwrap().is_empty());
        assert!(matches!(
            recipient.auth_mut().accept_pending_invitation(&invite.id),
            Err(Error::Forbidden)
        ));
        assert!(matches!(
            recipient.auth_mut().decline_invitation(&invite.id),
            Err(Error::Forbidden)
        ));
        assert_eq!(peer.auth_mut().accept_invitation(&mail.code).unwrap(), org);
        assert!(peer.auth().pending_invitations().unwrap().is_empty());
        assert!(peer.auth_mut().decline_invitation(&invite.id).is_err());
    }

    #[tokio::test]
    async fn renames_preserve_ids_and_roll_back_with_the_audit_event() {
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
        ctx.register("owner@example.invalid", "original passphrase")
            .unwrap();
        let actor = ctx.require_user().unwrap().id;
        let org = ctx.auth_mut().create_organization("North").unwrap();
        let team = ctx.auth_mut().create_team(&org, "Build").unwrap();
        ctx.auth_mut().create_team(&org, "Sales").unwrap();
        ctx.auth_mut().add_team_member(&org, &team, actor).unwrap();
        for name in ["  ", "Bad\nname", &"x".repeat(81)] {
            assert!(matches!(
                ctx.auth_mut().rename_organization(&org, name),
                Err(Error::Invalid(_))
            ));
            assert!(matches!(
                ctx.auth_mut().rename_team(&org, &team, name),
                Err(Error::Invalid(_))
            ));
        }
        assert!(matches!(
            ctx.auth_mut().rename_team(&org, &team, "SALES"),
            Err(Error::Invalid(_))
        ));
        ctx.auth_mut().rename_organization(&org, " North ").unwrap();
        ctx.auth_mut().rename_team(&org, &team, "Build").unwrap();
        assert_eq!(ctx.auth().organization_audit_log().unwrap().len(), 4);

        ctx.db
            .execute_batch(
                "CREATE TEMP TRIGGER fail_log BEFORE INSERT ON zidren_audit_log
             BEGIN SELECT RAISE(ABORT, 'log unavailable'); END;",
            )
            .unwrap();
        assert!(ctx.auth_mut().rename_organization(&org, "Other").is_err());
        assert!(ctx.auth_mut().rename_team(&org, &team, "Other").is_err());
        ctx.db.execute_batch("DROP TRIGGER fail_log").unwrap();
        ctx.auth_mut()
            .rename_organization(&org, " North Labs ")
            .unwrap();
        ctx.auth_mut().rename_team(&org, &team, " BUILD ").unwrap();
        let directory = ctx.auth().organization_directory().unwrap().unwrap();
        assert_eq!(directory.organization.id, org);
        assert_eq!(directory.organization.name, "North Labs");
        let renamed = directory.teams.iter().find(|t| t.id == team).unwrap();
        assert_eq!(renamed.name, "BUILD");
        assert_eq!(renamed.members[0].id, actor);
        let events = ctx.auth().organization_audit_log().unwrap();
        assert_eq!(events.len(), 6);
        assert_eq!(events[0].target, "Build → BUILD");
        assert_eq!(events[1].target, "North → North Labs");
    }

    #[tokio::test]
    async fn scoped_work_rechecks_sessions_and_rolls_back() {
        let file = tempfile::NamedTempFile::new().unwrap();
        db::migrate(file.path(), &[]).unwrap();
        db::migrate(file.path(), &[]).unwrap();
        let start = || {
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
        let mut ctx = start();
        let mut peer = start();
        ctx.guest().unwrap();
        assert!(matches!(
            ctx.auth_mut().create_organization("Guest"),
            Err(Error::Forbidden)
        ));
        ctx.logout().unwrap();
        let email = "owner@example.invalid";
        let password = "original passphrase";
        ctx.register(email, password).unwrap();
        let first = ctx.auth_mut().create_organization("First").unwrap();
        let second = ctx.auth_mut().create_organization("Second").unwrap();
        assert_eq!(
            ctx.auth().active_organization().unwrap().unwrap().id,
            second
        );
        assert!(matches!(
            ctx.with_organization(&first, Role::Member, |_, _| Ok(())),
            Err(Error::Forbidden)
        ));
        ctx.auth_mut().switch_organization(&first).unwrap();
        let result = ctx.with_organization(&first, Role::Owner, |tx, org| {
            tx.execute(
                "UPDATE zidren_organizations SET name='Changed' WHERE id=?1",
                [&org.id],
            )?;
            Err::<(), _>(invalid("abort"))
        });
        assert!(matches!(result, Err(Error::Invalid(_))));
        let dir = ctx.auth().organization_directory().unwrap().unwrap();
        assert_eq!(dir.organization.name, "First");
        assert_eq!(dir.members.len(), 1);
        peer.login(email, password).unwrap();
        peer.auth_mut().revoke_other_sessions().unwrap();
        assert!(ctx.auth().active_organization().unwrap().is_none());
        assert!(ctx.auth().organization_directory().unwrap().is_none());
        assert!(matches!(
            ctx.auth_mut().create_team(&first, "Denied"),
            Err(Error::Forbidden)
        ));
        assert!(matches!(
            ctx.auth_mut().switch_organization(&second),
            Err(Error::Forbidden)
        ));
    }
}
