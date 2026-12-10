-- Migration 050: rename the persisted external user type to `external`.
--
-- `users.user_type` carried a legacy label for externally provisioned
-- accounts. SQLite cannot alter a CHECK constraint, so the table is rebuilt
-- with the renamed value (same pattern as migration 030). Every column that
-- later migrations added is copied, including `encryption_secret` (the root of
-- the storage-encryption key: losing it would orphan every stored credential)
-- and the adoption marker columns.

PRAGMA foreign_keys = OFF;

CREATE TABLE users_new (
    id                 TEXT PRIMARY KEY NOT NULL,
    user_type          TEXT NOT NULL DEFAULT 'local'
                           CHECK(user_type IN ('local', 'external')),
    external_user_id   TEXT,
    username           TEXT,
    email              TEXT,
    password_hash      TEXT,
    avatar_path        TEXT,
    jwt_secret         TEXT,
    status             TEXT NOT NULL DEFAULT 'active'
                           CHECK(status IN ('active', 'disabled')),
    session_generation INTEGER NOT NULL DEFAULT 0,
    created_at         INTEGER NOT NULL,
    updated_at         INTEGER NOT NULL,
    last_login         INTEGER,
    adopted_by         TEXT,
    adopted_at         INTEGER,
    encryption_secret  TEXT,
    CHECK (
        (user_type = 'local' AND password_hash IS NOT NULL)
        OR
        (user_type = 'external')
    ),
    CHECK (
        (external_user_id IS NULL)
        OR
        (length(external_user_id) > 0)
    )
);

INSERT INTO users_new (
    id,
    user_type,
    external_user_id,
    username,
    email,
    password_hash,
    avatar_path,
    jwt_secret,
    status,
    session_generation,
    created_at,
    updated_at,
    last_login,
    adopted_by,
    adopted_at,
    encryption_secret
)
SELECT
    id,
    CASE WHEN user_type = 'local' THEN 'local' ELSE 'external' END,
    external_user_id,
    username,
    email,
    password_hash,
    avatar_path,
    jwt_secret,
    status,
    session_generation,
    created_at,
    updated_at,
    last_login,
    adopted_by,
    adopted_at,
    encryption_secret
FROM users;

CREATE TEMP TABLE external_user_type_checks (
    ok INTEGER NOT NULL CHECK (ok = 1)
);

INSERT INTO external_user_type_checks (ok)
SELECT CASE
    WHEN (SELECT COUNT(*) FROM users_new) = (SELECT COUNT(*) FROM users)
    THEN 1
    ELSE 0
END;

DROP TABLE external_user_type_checks;

DROP TABLE users;
ALTER TABLE users_new RENAME TO users;

CREATE UNIQUE INDEX idx_users_local_username
    ON users(username)
    WHERE user_type = 'local' AND username IS NOT NULL;
CREATE UNIQUE INDEX idx_users_email
    ON users(email)
    WHERE email IS NOT NULL;
CREATE UNIQUE INDEX idx_users_external_user
    ON users(user_type, external_user_id)
    WHERE external_user_id IS NOT NULL;
CREATE INDEX idx_users_username ON users(username);
CREATE INDEX idx_users_status ON users(status);

PRAGMA foreign_keys = ON;
