CREATE TABLE tasks (
    id INTEGER PRIMARY KEY,
    owner INTEGER NOT NULL REFERENCES zidren_users(id) ON DELETE CASCADE,
    title TEXT NOT NULL CHECK(length(title) BETWEEN 1 AND 120),
    category TEXT NOT NULL CHECK(category IN ('Product', 'Design', 'Engineering', 'Marketing')),
    done INTEGER NOT NULL DEFAULT 0 CHECK(done IN (0, 1))
);
CREATE INDEX tasks_by_owner ON tasks(owner, id DESC);
