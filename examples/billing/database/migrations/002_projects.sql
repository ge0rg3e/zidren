CREATE TABLE billing_projects (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE
);
CREATE INDEX billing_projects_owner ON billing_projects(user_id);
