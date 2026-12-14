CREATE TABLE billing_receipts (
    session_id TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE
);
