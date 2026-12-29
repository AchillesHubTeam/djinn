CREATE TABLE IF NOT EXISTS whitelist_users (
    user_id TEXT PRIMARY KEY,
    added_by TEXT NOT NULL,
    added_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS whitelist_roles (
    role_id TEXT PRIMARY KEY,
    guild_id TEXT NOT NULL,
    added_by TEXT NOT NULL,
    added_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS audit_events (
    id TEXT PRIMARY KEY,
    ts INTEGER NOT NULL,
    guild_id TEXT,
    actor_id TEXT NOT NULL,
    action TEXT NOT NULL,
    risk TEXT NOT NULL,
    target_type TEXT,
    target_id TEXT,
    ok INTEGER NOT NULL,
    summary TEXT NOT NULL,
    evidence_json TEXT,
    error_code TEXT
);
