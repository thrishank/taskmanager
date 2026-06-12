-- Add migration script here
CREATE TABLE tasks (
    id UUID PRIMARY KEY,

    title TEXT NOT NULL,

    description TEXT,

    status TEXT NOT NULL DEFAULT 'todo',

    priority TEXT NOT NULL,

    created_by_id UUID NOT NULL REFERENCES users(id),

    assigned_to_id UUID REFERENCES users(id),

    created_at TIMESTAMP NOT NULL DEFAULT NOW(),

    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);
