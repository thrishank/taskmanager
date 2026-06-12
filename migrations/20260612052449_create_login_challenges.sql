-- Add migration script here
CREATE TABLE login_challenges (
    id UUID PRIMARY KEY,

    user_id UUID NOT NULL REFERENCES users(id),

    code_hash TEXT NOT NULL,

    expires_at TIMESTAMP NOT NULL,

    used BOOLEAN NOT NULL DEFAULT FALSE,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
