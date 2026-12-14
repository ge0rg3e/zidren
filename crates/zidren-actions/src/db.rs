use super::*;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};

pub fn open(path: &Path) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    db.pragma_update(None, "foreign_keys", true)?;
    Ok(db)
}

pub fn migrate(path: &Path, migrations: &[(&str, &str)]) -> Result<()> {
    let mut db = open(path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    tx.execute_batch("
        CREATE TABLE IF NOT EXISTS zidren_users(
            id INTEGER PRIMARY KEY, email TEXT NOT NULL UNIQUE, password_hash TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_guests(
            id INTEGER PRIMARY KEY REFERENCES zidren_users(id) ON DELETE CASCADE, expires INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_sessions(
            token_hash TEXT PRIMARY KEY, user_id INTEGER REFERENCES zidren_users(id) ON DELETE CASCADE,
            expires INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS zidren_expiry ON zidren_sessions(expires);
        CREATE TABLE IF NOT EXISTS zidren_organizations(
            id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_stripe_organizations(
            organization_id TEXT NOT NULL, live INTEGER NOT NULL,
            request_key TEXT NOT NULL UNIQUE, customer_id TEXT UNIQUE,
            PRIMARY KEY(organization_id,live),
            FOREIGN KEY(organization_id) REFERENCES zidren_organizations(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS zidren_stripe_snapshots(
            customer_id TEXT NOT NULL, live INTEGER NOT NULL,
            revision TEXT NOT NULL, payload TEXT NOT NULL, synced INTEGER NOT NULL,
            PRIMARY KEY(customer_id,live)
        );
        CREATE TABLE IF NOT EXISTS zidren_credit_orders(
            session_id TEXT NOT NULL, live INTEGER NOT NULL, customer_id TEXT NOT NULL,
            price_id TEXT NOT NULL, amount INTEGER NOT NULL, currency TEXT NOT NULL,
            credits INTEGER NOT NULL, intent_id TEXT, PRIMARY KEY(session_id,live),
            UNIQUE(intent_id,live)
        );
        CREATE INDEX IF NOT EXISTS zidren_credit_customer ON zidren_credit_orders(customer_id,live,intent_id);
        CREATE TABLE IF NOT EXISTS zidren_credit_refunds(
            intent_id TEXT NOT NULL, live INTEGER NOT NULL, PRIMARY KEY(intent_id,live)
        );
        CREATE TABLE IF NOT EXISTS zidren_credit_balances(
            customer_id TEXT NOT NULL, live INTEGER NOT NULL, balance INTEGER NOT NULL,
            PRIMARY KEY(customer_id,live)
        );
        CREATE TABLE IF NOT EXISTS zidren_credit_debits(
            customer_id TEXT NOT NULL, live INTEGER NOT NULL, operation_id TEXT NOT NULL,
            credits INTEGER NOT NULL, created INTEGER NOT NULL, PRIMARY KEY(customer_id,live,operation_id)
        );
        CREATE TABLE IF NOT EXISTS zidren_stripe_trials(
            customer_id TEXT NOT NULL, live INTEGER NOT NULL, attempt TEXT NOT NULL,
            created INTEGER NOT NULL, PRIMARY KEY(customer_id,live)
        );
        CREATE TABLE IF NOT EXISTS zidren_memberships(
            organization_id TEXT NOT NULL REFERENCES zidren_organizations(id) ON DELETE CASCADE,
            user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE,
            role TEXT NOT NULL CHECK(role IN ('owner','admin','member')),
            PRIMARY KEY(organization_id,user_id)
        );
        CREATE UNIQUE INDEX IF NOT EXISTS zidren_single_owner
            ON zidren_memberships(organization_id) WHERE role='owner';
        CREATE INDEX IF NOT EXISTS zidren_user_organizations ON zidren_memberships(user_id);
        CREATE TABLE IF NOT EXISTS zidren_ownership_transfers(
            organization_id TEXT PRIMARY KEY NOT NULL,
            id TEXT NOT NULL UNIQUE,
            owner INTEGER NOT NULL, recipient INTEGER NOT NULL CHECK(recipient<>owner),
            session TEXT NOT NULL REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            code_hash TEXT, expires INTEGER NOT NULL,
            FOREIGN KEY(organization_id,owner) REFERENCES zidren_memberships ON DELETE CASCADE,
            FOREIGN KEY(organization_id,recipient) REFERENCES zidren_memberships ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS zidren_audit_log(
            id INTEGER NOT NULL,
            organization_id TEXT NOT NULL REFERENCES zidren_organizations(id) ON DELETE CASCADE,
            actor_email TEXT NOT NULL,
            action TEXT NOT NULL,
            target TEXT NOT NULL,
            created INTEGER NOT NULL,
            PRIMARY KEY(organization_id,id)
        ) WITHOUT ROWID;
        CREATE TABLE IF NOT EXISTS zidren_active_organizations(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            organization_id TEXT NOT NULL, user_id INTEGER NOT NULL,
            FOREIGN KEY(organization_id,user_id) REFERENCES zidren_memberships ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS zidren_invitations(
            id TEXT PRIMARY KEY NOT NULL, organization_id TEXT NOT NULL, sender INTEGER NOT NULL,
            email TEXT NOT NULL, code_hash TEXT NOT NULL UNIQUE, expires INTEGER NOT NULL,
            UNIQUE(organization_id,email),
            FOREIGN KEY(organization_id,sender) REFERENCES zidren_memberships ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS zidren_invite_expiry ON zidren_invitations(expires);
        CREATE INDEX IF NOT EXISTS zidren_invite_inbox ON zidren_invitations(email,expires);
        CREATE TABLE IF NOT EXISTS zidren_teams(
            organization_id TEXT NOT NULL REFERENCES zidren_organizations(id) ON DELETE CASCADE,
            id TEXT NOT NULL, name TEXT NOT NULL COLLATE NOCASE,
            PRIMARY KEY(organization_id,id), UNIQUE(organization_id,name)
        );
        CREATE TABLE IF NOT EXISTS zidren_team_members(
            organization_id TEXT NOT NULL, team_id TEXT NOT NULL, user_id INTEGER NOT NULL,
            PRIMARY KEY(organization_id,team_id,user_id),
            FOREIGN KEY(organization_id,team_id) REFERENCES zidren_teams ON DELETE CASCADE,
            FOREIGN KEY(organization_id,user_id) REFERENCES zidren_memberships ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS zidren_passkey_users(
            user_id INTEGER PRIMARY KEY REFERENCES zidren_users(id) ON DELETE CASCADE,
            handle TEXT NOT NULL UNIQUE
        );
        CREATE TABLE IF NOT EXISTS zidren_passkeys(
            credential_id BLOB PRIMARY KEY NOT NULL, public_id TEXT NOT NULL UNIQUE,
            user_id INTEGER NOT NULL REFERENCES zidren_passkey_users(user_id) ON DELETE CASCADE,
            name TEXT NOT NULL, data TEXT NOT NULL, created INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS zidren_passkeys_user ON zidren_passkeys(user_id);
        CREATE TABLE IF NOT EXISTS zidren_passkey_challenges(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            state TEXT NOT NULL, expires INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS zidren_passkey_expiry ON zidren_passkey_challenges(expires);
        CREATE TABLE IF NOT EXISTS zidren_totp_setup(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            secret BLOB NOT NULL, expires INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_totp(
            user_id INTEGER PRIMARY KEY REFERENCES zidren_users(id) ON DELETE CASCADE,
            secret BLOB NOT NULL, last_step INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_backup_codes(
            user_id INTEGER NOT NULL REFERENCES zidren_totp(user_id) ON DELETE CASCADE,
            code_hash TEXT NOT NULL, PRIMARY KEY(user_id,code_hash)
        );
        CREATE INDEX IF NOT EXISTS zidren_account_sessions ON zidren_sessions(user_id,expires);
        CREATE TABLE IF NOT EXISTS zidren_session_devices(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            public_id TEXT NOT NULL UNIQUE, device TEXT NOT NULL
        );
        INSERT INTO zidren_session_devices(session,public_id,device)
        SELECT token_hash, lower(hex(randomblob(16))), 'Unknown device'
        FROM zidren_sessions s WHERE user_id IS NOT NULL AND expires>unixepoch()
        AND NOT EXISTS(SELECT 1 FROM zidren_session_devices d WHERE d.session=s.token_hash);
        CREATE TABLE IF NOT EXISTS zidren_oauth_states(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            provider TEXT NOT NULL, state_hash TEXT NOT NULL, verifier TEXT NOT NULL,
            expires INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_identities(
            provider TEXT NOT NULL, subject TEXT NOT NULL,
            user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE,
            PRIMARY KEY(provider,subject)
        );
        CREATE TABLE IF NOT EXISTS zidren_attempts(
            account TEXT PRIMARY KEY, attempts INTEGER NOT NULL, expires INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_codes(
            user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE,
            email TEXT NOT NULL, purpose TEXT NOT NULL, code_hash TEXT NOT NULL UNIQUE,
            expires INTEGER NOT NULL, PRIMARY KEY(user_id,purpose)
        );
        CREATE TABLE IF NOT EXISTS zidren_verified(
            user_id INTEGER PRIMARY KEY REFERENCES zidren_users(id) ON DELETE CASCADE,
            email TEXT NOT NULL, verified_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_notices(
            session TEXT PRIMARY KEY REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE,
            path TEXT NOT NULL, message TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_cache(
            cache_key VARCHAR(64) PRIMARY KEY NOT NULL, content TEXT NOT NULL, expires BIGINT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS zidren_cache_expiry ON zidren_cache(expires);
        CREATE TABLE IF NOT EXISTS zidren_schedules(
            schedule_key VARCHAR(80) PRIMARY KEY NOT NULL, period_secs BIGINT NOT NULL,
            phase_secs BIGINT NOT NULL, next_at BIGINT NOT NULL,
            last_job VARCHAR(64), dispatches BIGINT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_jobs(
            job_id TEXT PRIMARY KEY NOT NULL, user_id INTEGER,
            job_name TEXT NOT NULL, payload TEXT NOT NULL, result_json TEXT,
            status TEXT NOT NULL, attempts INTEGER NOT NULL, max_attempts INTEGER NOT NULL,
            created INTEGER NOT NULL, run_at INTEGER NOT NULL, finished INTEGER, claim TEXT,
            FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS zidren_jobs_due ON zidren_jobs(status,run_at);
        CREATE INDEX IF NOT EXISTS zidren_jobs_owner ON zidren_jobs(user_id,created);
        CREATE INDEX IF NOT EXISTS zidren_jobs_finished ON zidren_jobs(finished);
        CREATE TABLE IF NOT EXISTS zidren_files(
            file_id TEXT PRIMARY KEY, user_id INTEGER NOT NULL,
            folder TEXT NOT NULL, file_name TEXT NOT NULL,
            mime TEXT NOT NULL, size_bytes INTEGER NOT NULL, created INTEGER NOT NULL,
            backend TEXT NOT NULL, checksum TEXT NOT NULL,
            share_hash TEXT, share_until INTEGER,
            FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS zidren_files_owner ON zidren_files(user_id,folder,created);
        CREATE TABLE IF NOT EXISTS zidren_stripe_events(
            event_id TEXT PRIMARY KEY, claim TEXT NOT NULL, started INTEGER NOT NULL, completed INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS zidren_stripe_operations(
            operation_id TEXT NOT NULL, live INTEGER NOT NULL, fingerprint TEXT NOT NULL,
            operator_id INTEGER NOT NULL, created INTEGER NOT NULL, result_id TEXT,
            PRIMARY KEY(operation_id,live)
        );
        CREATE TABLE IF NOT EXISTS zidren_stripe_customers(
            user_id INTEGER NOT NULL, live INTEGER NOT NULL,
            request_key TEXT NOT NULL UNIQUE, customer_id TEXT UNIQUE,
            PRIMARY KEY(user_id,live),
            FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS zidren_migrations(name TEXT PRIMARY KEY, checksum TEXT NOT NULL);
    ")?;
    // Older invitations remain organization-only. The same migration runs on fresh databases.
    if !tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info('zidren_invitations') WHERE name='team_id')",
        [],
        |r| r.get::<_, bool>(0),
    )? {
        tx.execute("ALTER TABLE zidren_invitations ADD COLUMN team_id TEXT", [])?;
    }
    for (name, sql) in migrations {
        let hash = digest(&sql.replace("\r\n", "\n"));
        let previous: Option<String> = tx
            .query_row(
                "SELECT checksum FROM zidren_migrations WHERE name=?1",
                [name],
                |r| r.get(0),
            )
            .optional()?;
        match previous {
            Some(old) if old != hash => {
                return Err(Error::Internal(format!(
                    "Applied migration {name} has changed. Add a new migration."
                )));
            }
            Some(_) => continue,
            None => {
                tx.execute_batch(sql)?;
                tx.execute(
                    "INSERT INTO zidren_migrations VALUES (?1,?2)",
                    [*name, &hash],
                )?;
            }
        }
    }
    tx.commit()?;
    Ok(())
}
