CREATE TABLE billing_events (
    event_id TEXT PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE,
    kind TEXT NOT NULL,
    status TEXT NOT NULL
);
CREATE INDEX billing_events_owner ON billing_events(user_id);
