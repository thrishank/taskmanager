-- Add migration script here
CREATE TABLE email_logs (
    id UUID PRIMARY KEY,

    email TEXT NOT NULL,

    code TEXT NOT NULL,

    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);
