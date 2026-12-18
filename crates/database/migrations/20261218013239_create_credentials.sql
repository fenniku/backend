CREATE TABLE credentials (
    id TEXT PRIMARY KEY,
    user_id TEXT NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    type TEXT NOT NULL,
    data JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    CONSTRAINT credentials_type_valid
        CHECK (type = 'password'),

    CONSTRAINT credentials_data_type_matches
        CHECK (data ->> 'type' = type)
);

CREATE UNIQUE INDEX credentials_password_user_id_idx
    ON credentials (user_id)
    WHERE type = 'password';
