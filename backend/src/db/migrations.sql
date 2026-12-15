PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS users (
  id TEXT PRIMARY KEY,                    -- ULID/UUIDv7
  email TEXT NOT NULL UNIQUE,
  password_hash TEXT,                     -- Argon2id (nullable if OAuth-only)
  full_name TEXT NOT NULL,
  oauth_provider TEXT,                    -- 'google' | NULL
  oauth_subject TEXT,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS sessions (
  id TEXT PRIMARY KEY,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  active_workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  token_hash TEXT NOT NULL UNIQUE,        -- SHA-256 of opaque HTTP-only session cookie
  expires_at TEXT NOT NULL,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS workspaces (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  slug TEXT NOT NULL UNIQUE,
  plan TEXT NOT NULL DEFAULT 'free' CHECK (plan IN ('free', 'starter', 'growth', 'agency')),
  monthly_audit_limit INTEGER NOT NULL DEFAULT 10,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS workspace_members (
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  role TEXT NOT NULL CHECK (role IN ('owner', 'admin', 'member', 'viewer')),
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS audits (
  id TEXT PRIMARY KEY,
  workspace_id TEXT REFERENCES workspaces(id) ON DELETE CASCADE, -- NULL only for ephemeral anonymous audits
  created_by_user_id TEXT REFERENCES users(id) ON DELETE SET NULL,
  target_url TEXT NOT NULL,
  source_mode TEXT NOT NULL CHECK (source_mode IN ('url', 'html_paste')),
  overall_score INTEGER NOT NULL CHECK (overall_score BETWEEN 0 AND 100),
  cro_score INTEGER NOT NULL CHECK (cro_score BETWEEN 0 AND 100),
  seo_score INTEGER NOT NULL CHECK (seo_score BETWEEN 0 AND 100),
  geo_score INTEGER NOT NULL CHECK (geo_score BETWEEN 0 AND 100),
  extracted_json TEXT NOT NULL,           -- Deterministic facts JSON
  report_json TEXT NOT NULL,              -- Validated AI AuditReport JSON
  model_used TEXT NOT NULL,
  latency_ms INTEGER NOT NULL,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE IF NOT EXISTS audit_shares (
  public_token TEXT PRIMARY KEY,          -- 32-byte URL-safe random token
  audit_id TEXT NOT NULL REFERENCES audits(id) ON DELETE CASCADE,
  workspace_id TEXT NOT NULL REFERENCES workspaces(id) ON DELETE CASCADE,
  created_by_user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  revoked_at TEXT,
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE INDEX IF NOT EXISTS idx_audits_workspace_created ON audits(workspace_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_members_user ON workspace_members(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_user ON sessions(user_id);
