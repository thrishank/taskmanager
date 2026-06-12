-- Add migration script here
CREATE TABLE users (
    id UUID PRIMARY KEY,

    full_name TEXT NOT NULL,

    email TEXT NOT NULL UNIQUE,

    hashed_password TEXT NOT NULL,

    role TEXT NOT NULL CHECK(role IN ('admin', 'staff')),

    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);
