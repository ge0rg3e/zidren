CREATE TABLE IF NOT EXISTS zidren_identity_guard(id BIGINT PRIMARY KEY) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_users(
    id BIGINT AUTO_INCREMENT PRIMARY KEY, email VARCHAR(255) NOT NULL UNIQUE, password_hash VARCHAR(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_cache(
    cache_key VARCHAR(64) PRIMARY KEY NOT NULL, content TEXT NOT NULL, expires BIGINT NOT NULL, INDEX(expires)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_schedules(
    schedule_key VARCHAR(80) PRIMARY KEY NOT NULL, period_secs BIGINT NOT NULL,
    phase_secs BIGINT NOT NULL, next_at BIGINT NOT NULL,
    last_job VARCHAR(64), dispatches BIGINT NOT NULL
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_jobs(
    job_id VARCHAR(64) PRIMARY KEY NOT NULL, user_id BIGINT,
    job_name VARCHAR(80) NOT NULL, payload TEXT NOT NULL, result_json TEXT,
    status VARCHAR(16) NOT NULL, attempts BIGINT NOT NULL, max_attempts BIGINT NOT NULL,
    created BIGINT NOT NULL, run_at BIGINT NOT NULL, finished BIGINT, claim VARCHAR(64),
    INDEX(status,run_at), INDEX(user_id,created), INDEX(finished),
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_files(
    file_id VARCHAR(64) PRIMARY KEY, user_id BIGINT NOT NULL,
    folder VARCHAR(64) NOT NULL, file_name VARCHAR(255) NOT NULL,
    mime VARCHAR(64) NOT NULL, size_bytes BIGINT NOT NULL, created BIGINT NOT NULL,
    backend VARCHAR(64) NOT NULL, checksum VARCHAR(64) NOT NULL,
    share_hash VARCHAR(64), share_until BIGINT,
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_events(
    event_id VARCHAR(255) PRIMARY KEY, claim VARCHAR(255) NOT NULL, started BIGINT NOT NULL, completed BIGINT NOT NULL
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_operations(
    operation_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, fingerprint VARCHAR(255) NOT NULL,
    operator_id BIGINT NOT NULL, created BIGINT NOT NULL, result_id VARCHAR(255),
    PRIMARY KEY(operation_id,live)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_customers(
    user_id BIGINT NOT NULL, live BIGINT NOT NULL,
    request_key VARCHAR(255) NOT NULL UNIQUE, customer_id VARCHAR(255) UNIQUE,
    PRIMARY KEY(user_id,live),
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_guests(
    id BIGINT PRIMARY KEY, expires BIGINT NOT NULL,
    FOREIGN KEY(id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_sessions(
    token_hash VARCHAR(255) PRIMARY KEY, user_id BIGINT,
    expires BIGINT NOT NULL, INDEX(expires),
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;

CREATE TABLE IF NOT EXISTS zidren_organizations(
    id VARCHAR(255) PRIMARY KEY NOT NULL, name VARCHAR(255) NOT NULL
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_organizations(
    organization_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL,
    request_key VARCHAR(255) NOT NULL UNIQUE, customer_id VARCHAR(255) UNIQUE,
    PRIMARY KEY(organization_id,live),
    FOREIGN KEY(organization_id) REFERENCES zidren_organizations(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_snapshots(
    customer_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL,
    revision VARCHAR(255) NOT NULL, payload LONGTEXT NOT NULL, synced BIGINT NOT NULL,
    PRIMARY KEY(customer_id,live)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_credit_orders(
    session_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, customer_id VARCHAR(255) NOT NULL,
    price_id VARCHAR(255) NOT NULL, amount BIGINT NOT NULL, currency VARCHAR(255) NOT NULL,
    credits BIGINT NOT NULL, intent_id VARCHAR(255), PRIMARY KEY(session_id,live),
    UNIQUE(intent_id,live), INDEX(customer_id,live,intent_id)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_credit_refunds(
    intent_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, PRIMARY KEY(intent_id,live)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_credit_balances(
    customer_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, balance BIGINT NOT NULL,
    PRIMARY KEY(customer_id,live)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_credit_debits(
    customer_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, operation_id VARCHAR(255) NOT NULL,
    credits BIGINT NOT NULL, created BIGINT NOT NULL, PRIMARY KEY(customer_id,live,operation_id)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_stripe_trials(
    customer_id VARCHAR(255) NOT NULL, live BIGINT NOT NULL, attempt VARCHAR(255) NOT NULL,
    created BIGINT NOT NULL, PRIMARY KEY(customer_id,live)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_memberships(
    organization_id VARCHAR(255) NOT NULL,
    user_id BIGINT NOT NULL,
    role VARCHAR(16) NOT NULL CHECK(role IN ('owner','admin','member')),
    sole_owner TINYINT GENERATED ALWAYS AS (IF(role='owner',1,NULL)) STORED,
    UNIQUE(organization_id,sole_owner),
    INDEX(user_id), PRIMARY KEY(organization_id,user_id),
    FOREIGN KEY(organization_id) REFERENCES zidren_organizations(id) ON DELETE CASCADE,
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;


CREATE TABLE IF NOT EXISTS zidren_ownership_transfers(
    organization_id VARCHAR(255) PRIMARY KEY NOT NULL,
    id VARCHAR(255) NOT NULL UNIQUE,
    owner BIGINT NOT NULL, recipient BIGINT NOT NULL, CHECK(recipient<>owner),
    session VARCHAR(255) NOT NULL,
    code_hash VARCHAR(255), expires BIGINT NOT NULL,
    FOREIGN KEY(organization_id,owner) REFERENCES zidren_memberships(organization_id,user_id) ON DELETE CASCADE,
    FOREIGN KEY(organization_id,recipient) REFERENCES zidren_memberships(organization_id,user_id) ON DELETE CASCADE,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_audit_log(
    id BIGINT NOT NULL,
    organization_id VARCHAR(255) NOT NULL,
    actor_email VARCHAR(255) NOT NULL,
    action VARCHAR(255) NOT NULL,
    target TEXT NOT NULL,
    created BIGINT NOT NULL,
    PRIMARY KEY(organization_id,id),
    FOREIGN KEY(organization_id) REFERENCES zidren_organizations(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_active_organizations(
    session VARCHAR(255) PRIMARY KEY,
    organization_id VARCHAR(255) NOT NULL, user_id BIGINT NOT NULL,
    FOREIGN KEY(organization_id,user_id) REFERENCES zidren_memberships(organization_id,user_id) ON DELETE CASCADE,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_invitations(
    id VARCHAR(255) PRIMARY KEY NOT NULL, organization_id VARCHAR(255) NOT NULL, sender BIGINT NOT NULL,
    email VARCHAR(255) NOT NULL, code_hash VARCHAR(255) NOT NULL UNIQUE, expires BIGINT NOT NULL,
    team_id VARCHAR(255), UNIQUE(organization_id,email), INDEX(email,expires), INDEX(expires),
    FOREIGN KEY(organization_id,sender) REFERENCES zidren_memberships(organization_id,user_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;


CREATE TABLE IF NOT EXISTS zidren_teams(
    organization_id VARCHAR(255) NOT NULL,
    id VARCHAR(255) NOT NULL, name VARCHAR(255) COLLATE utf8mb4_unicode_ci NOT NULL,
    PRIMARY KEY(organization_id,id), UNIQUE(organization_id,name),
    FOREIGN KEY(organization_id) REFERENCES zidren_organizations(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_team_members(
    organization_id VARCHAR(255) NOT NULL, team_id VARCHAR(255) NOT NULL, user_id BIGINT NOT NULL,
    PRIMARY KEY(organization_id,team_id,user_id),
    FOREIGN KEY(organization_id,team_id) REFERENCES zidren_teams(organization_id,id) ON DELETE CASCADE,
    FOREIGN KEY(organization_id,user_id) REFERENCES zidren_memberships(organization_id,user_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_passkey_users(
    user_id BIGINT PRIMARY KEY,
    handle VARCHAR(255) NOT NULL UNIQUE,
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_passkeys(
    credential_id VARBINARY(1024) PRIMARY KEY NOT NULL, public_id VARCHAR(255) NOT NULL UNIQUE,
    user_id BIGINT NOT NULL,
    name VARCHAR(255) NOT NULL, data TEXT NOT NULL, created BIGINT NOT NULL,
    FOREIGN KEY(user_id) REFERENCES zidren_passkey_users(user_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;

CREATE TABLE IF NOT EXISTS zidren_passkey_challenges(
    session VARCHAR(255) PRIMARY KEY,
    state TEXT NOT NULL, expires BIGINT NOT NULL,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;

CREATE TABLE IF NOT EXISTS zidren_totp_setup(
    session VARCHAR(255) PRIMARY KEY,
    secret BLOB NOT NULL, expires BIGINT NOT NULL,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_totp(
    user_id BIGINT PRIMARY KEY,
    secret BLOB NOT NULL, last_step BIGINT NOT NULL,
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_backup_codes(
    user_id BIGINT NOT NULL,
    code_hash VARCHAR(255) NOT NULL, PRIMARY KEY(user_id,code_hash),
    FOREIGN KEY(user_id) REFERENCES zidren_totp(user_id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;

CREATE TABLE IF NOT EXISTS zidren_session_devices(
    session VARCHAR(255) PRIMARY KEY,
    public_id VARCHAR(255) NOT NULL UNIQUE, device TEXT NOT NULL,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_oauth_states(
    session VARCHAR(255) PRIMARY KEY,
    provider VARCHAR(64) NOT NULL, state_hash VARCHAR(255) NOT NULL, verifier VARCHAR(255) NOT NULL,
    expires BIGINT NOT NULL,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_identities(
    provider VARCHAR(64) NOT NULL, subject VARCHAR(500) NOT NULL,
    user_id BIGINT NOT NULL,
    PRIMARY KEY(provider,subject),
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_attempts(
    account VARCHAR(255) PRIMARY KEY, attempts BIGINT NOT NULL, expires BIGINT NOT NULL, INDEX(expires)
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_codes(
    user_id BIGINT NOT NULL,
    email VARCHAR(255) NOT NULL, purpose VARCHAR(255) NOT NULL, code_hash VARCHAR(255) NOT NULL UNIQUE,
    expires BIGINT NOT NULL, PRIMARY KEY(user_id,purpose),
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_verified(
    user_id BIGINT PRIMARY KEY,
    email VARCHAR(255) NOT NULL, verified_at BIGINT NOT NULL,
    FOREIGN KEY(user_id) REFERENCES zidren_users(id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
CREATE TABLE IF NOT EXISTS zidren_notices(
    session VARCHAR(255) PRIMARY KEY,
    path TEXT NOT NULL, message TEXT NOT NULL,
    FOREIGN KEY(session) REFERENCES zidren_sessions(token_hash) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARACTER SET utf8mb4 COLLATE utf8mb4_bin;
INSERT INTO zidren_identity_guard VALUES(1) ON DUPLICATE KEY UPDATE id=1;
