# ARCHITECTURE.md — ProductMend Technical Blueprint

## 1. Monorepo Layout
```text
productmend/
├── CLAUDE.md
├── AGENTS.md
├── PRODUCT.md
├── DESIGN.md
├── ARCHITECTURE.md
├── LICENSE
├── docs/
│   ├── CRO_GEO_RUBRIC.md
│   └── BUILD_PLAN.md
├── scripts/
│   └── bootstrap-skills.sh
├── backend/                     # Rust (Axum) + Turso-Rust
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── config.rs            # Typed env config (no unwrap panics in handlers)
│       ├── error.rs             # Unified AppError -> safe JSON error responses
│       ├── domain/              # SINGLE SOURCE OF TRUTH for domain models & DTOs
│       │   ├── mod.rs
│       │   ├── audit.rs         # ExtractedPage, AuditReport, RewritePayload, JsonLd
│       │   └── tenant.rs        # User, Workspace, Role, Permission, TenantContext
│       ├── db/                  # Turso-Rust (`turso`) connection + migrations + repos
│       │   ├── mod.rs
│       │   ├── migrations.sql
│       │   └── repos/
│       │       ├── auth_repo.rs
│       │       ├── workspace_repo.rs
│       │       └── audit_repo.rs
│       ├── auth/                # Centralized session, password (Argon2id), OAuth & RBAC
│       │   ├── mod.rs
│       │   ├── middleware.rs    # Resolves TenantContext once per request
│       │   └── rbac.rs          # Declarative Permission matrix
│       ├── services/
│       │   ├── ssrf_fetch.rs    # DNS-verified SSRF-safe URL fetcher
│       │   ├── turnstile.rs     # Cloudflare Turnstile verification
│       │   ├── rate_limit.rs    # Per-IP & per-workspace token-bucket limiter
│       │   ├── extractor.rs     # Deterministic HTML/SEO/GEO parser (`scraper`)
│       │   └── fireworks.rs     # Fireworks open-weight LLM client + strict JSON validation
│       └── routes/
│           ├── mod.rs
│           ├── health.rs
│           ├── auth.rs
│           ├── workspaces.rs
│           ├── audits.rs        # Free audit + Authenticated SSE audit + CRUD
│           └── public_share.rs  # Sanitized read-only `/r/:public_token`
└── frontend/                    # Pure SolidJS v2 + Tailwind CSS v4 (Bun + Vite)
    ├── package.json
    ├── tsconfig.json            # strict: true, noUnusedLocals, noUncheckedIndexedAccess
    └── src/
        ├── types/api.ts         # 1-to-1 mirror of backend DTOs (ONLY place for API types)
        ├── lib/api.ts           # Single typed HTTP + SSE client
        ├── components/
        │   ├── ui/              # 8 reusable primitives from DESIGN.md
        │   └── audit/           # BeforeAfterPreview, ScoreSummary, LeaksList, ExportTabs
        └── pages/
            ├── Landing.tsx      # Hero URL input + Turnstile + instant demo + Pricing
            ├── ReportView.tsx   # Used for both workspace & public `/r/:token` reports
            ├── Dashboard.tsx    # Multi-tenant audit history + workspace switcher
            └── Settings.tsx     # Team members & RBAC role management
```

## 2. Turso-Rust (`turso`) Database Schema (`backend/src/db/migrations.sql`)
Use the **Rust-native `turso` crate** (verify latest crate API via live docs before coding). Every multi-tenant table enforces `workspace_id` ownership.

```sql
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
  created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
  PRIMARY KEY (workspace_id, user_id)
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
```

## 3. Centralized Multi-Tenant RBAC Design
- **Roles:** `owner`, `admin`, `member`, `viewer`.
- **Permissions Matrix (`backend/src/auth/rbac.rs`):**
  - `AuditRead`: `owner`, `admin`, `member`, `viewer`
  - `AuditCreate`: `owner`, `admin`, `member`
  - `AuditShare`: `owner`, `admin`, `member`
  - `AuditDelete`: `owner`, `admin`
  - `MemberInvite` / `MemberRoleUpdate`: `owner`, `admin`
  - `WorkspaceManage`: `owner`
- **TenantContext Extractor:** Every authenticated route extracts `TenantContext { user_id, workspace_id, role }`.
  - Never accept `workspace_id` from client JSON payloads.
  - All repository functions (`list_audits`, `get_audit`, `create_share`, `delete_audit`) take `&TenantContext` and enforce `WHERE workspace_id = ?` in SQL.

## 4. Security Hardening Checklist
1. **SSRF-Safe URL Fetcher (`ssrf_fetch.rs`):**
   - Allow ONLY `http://` and `https://` schemes; reject credentials in URLs.
   - Resolve hostname via DNS **before** connecting; reject any IP in loopback (`127.0.0.0/8`, `::1`), RFC1918 private (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), link-local / cloud metadata (`169.254.0.0/16`, `fe80::/10`), CGNAT (`100.64.0.0/10`), or unique local IPv6 (`fc00::/7`).
   - Re-validate every redirect hop (max 3 redirects), enforce 8s connect/read timeout, and cap response body at **4 MB** (real Shopify pages routinely exceed 2 MB).
2. **Bot & Cost Protection:**
   - Verify Cloudflare Turnstile token server-side on `POST /api/v1/audits/free` (allow a dev bypass flag ONLY when `APP_ENV=development`).
   - Enforce in-memory + DB-backed rate limits: 2 anonymous audits/IP/hour; workspace monthly quotas by plan.
3. **Prompt Injection & XSS Defense:**
   - Strip `<script>`, `<style>`, `<noscript>`, and HTML comments before extraction; wrap untrusted scraped text inside explicit `<untrusted_page_data>...</untrusted_page_data>` delimiters in the LLM prompt.
   - Deserialize LLM output strictly via `serde` into `AuditReport`; reject/retry on schema violation.
   - Sanitize scraped image URLs (allow only `https://` or `http://`) and NEVER pass AI strings to `innerHTML`.
4. **Session & HTTP Security:**
   - HTTP-only, `Secure`, `SameSite=Lax` session cookies storing opaque random tokens (only SHA-256 hash stored in Turso).
   - Strict CORS allowlist (`FRONTEND_ORIGIN`), `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`, and CSP headers.

## 5. API Contract (v1)
- `GET /api/v1/health` — Liveness + Turso DB ping.
- `POST /api/v1/auth/register` | `POST /api/v1/auth/login` | `POST /api/v1/auth/logout` | `GET /api/v1/auth/me`
- `GET /api/v1/workspaces` | `POST /api/v1/workspaces/switch` | `GET /api/v1/workspaces/members` | `POST /api/v1/workspaces/members` | `PATCH /api/v1/workspaces/members/:user_id`
- `POST /api/v1/audits/free` — Turnstile + IP rate-limited anonymous audit (returns SSE stream ending with full `AuditResponse` + ephemeral `public_token`).
- `POST /api/v1/audits` — Authenticated (`AuditCreate`) SSE streaming audit saved to active workspace.
- `GET /api/v1/audits` — Authenticated (`AuditRead`) paginated workspace audit list.
- `GET /api/v1/audits/:id` — Authenticated (`AuditRead`) single workspace audit.
- `DELETE /api/v1/audits/:id` — Authenticated (`AuditDelete`).
- `POST /api/v1/audits/:id/share` — Authenticated (`AuditShare`) creates/returns `/r/:public_token`.
- `DELETE /api/v1/audits/:id/share` — Authenticated (`AuditShare`) revokes share link.
- `GET /api/v1/public/reports/:token` — Public read-only sanitized projection (no PII, no `workspace_id`).
