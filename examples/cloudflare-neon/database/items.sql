CREATE TABLE IF NOT EXISTS zidren_items (
    id integer GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    title text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120)
);

-- Pre-auth notes have no known owner and stay invisible.
ALTER TABLE zidren_items ADD COLUMN IF NOT EXISTS user_id bigint
    REFERENCES zidren_users(id) ON DELETE CASCADE;
CREATE INDEX IF NOT EXISTS zidren_items_owner ON zidren_items(user_id, id DESC);
