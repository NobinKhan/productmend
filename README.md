# ProductMend

**Turn any e-commerce product page URL into a scored CRO, SEO and AI-search (GEO) audit — plus a rewritten "Before vs. After" page and a copy-paste schema kit, in about ten seconds.**

ProductMend is built for Shopify, WooCommerce and custom-store merchants losing paid traffic to supplier-copied product descriptions, missing trust signals, and pages that are invisible to Google and AI search — and for agencies auditing multiple client stores from one workspace.

![ProductMend landing page: an inspection form with a sample audit](docs/landing.png)

## What it does

| Capability | Detail |
|---|---|
| **Anonymous free audit** | Paste a live product URL (Cloudflare Turnstile-protected, rate-limited per IP) → live SSE progress → full report. No sign-up. |
| **Measured, deterministic scores** | CRO / SEO / GEO / overall scores come from a pure-Rust extractor over the real page HTML — the LLM never invents scores or evidence. |
| **Before vs. After** | Renders the store's **actual scraped image and price** inside a high-converting layout, driven by typed JSON — never raw LLM HTML. |
| **Ship kit** | Copy rewritten headline/bullets/description/FAQs, a ready-to-paste HTML section, and validated `schema.org/Product` + `FAQPage` JSON-LD. |
| **Multi-tenant workspace** | Email/password auth (Argon2id), personal workspace, RBAC (owner/admin/member/viewer), audit history, revocable public share links at `/r/:token`. |
| **Paste-HTML fallback** | Stores that block scrapers or serve oversized pages can be audited from pasted HTML. |

![Audit report: verdict, failed checks, submitted vs. corrected page](docs/report.png)

## Architecture

```text
productmend/
├── backend/                 Rust (Axum 0.8) + Turso-Rust
│   └── src/
│       ├── domain/          Single source of truth for models & DTOs
│       ├── db/              Turso connection, migrations, repositories (all SQL)
│       ├── auth/            Argon2id, sessions, TenantContext extractor, RBAC matrix
│       ├── services/        ssrf_fetch · extractor · fireworks · turnstile · rate_limit
│       └── routes/          health · auth · workspaces · audits (SSE) · public share
└── frontend/                SolidJS 2 + Vite 8 + Tailwind CSS v4
    └── src/
        ├── types/api.ts     Mirrors backend DTOs 1:1
        ├── lib/api.ts       The only HTTP/SSE client
        ├── components/ui/   Eight primitives (Button, Card, Badge, ScoreBar,
        │                    Tabs, CopyBlock, Modal, Alert)
        └── pages/           Landing · ReportView · PublicReport
```

**Two-stage evaluation pipeline** (see [`docs/CRO_GEO_RUBRIC.md`](docs/CRO_GEO_RUBRIC.md)):

1. **Deterministic extraction** — product identity, headings, images/alt text, JSON-LD coverage (`Product`, `Offer`, `AggregateRating`, `Review`, `FAQPage`), price, CTA, trust microcopy. Scripts/styles/comments are stripped before text extraction.
2. **Fireworks open-weight model** — receives only the compact extracted facts inside `<untrusted_page_data>` tags and returns a strict `json_schema` report (scores, revenue leaks, rewritten page, SEO/GEO kit), validated with serde and retried once on schema violation.

**Security:** SSRF-safe fetching (scheme/credential checks, DNS-validated and IP-pinned per redirect hop, private/metadata/CGNAT/link-local blocking, 8s connect timeout, 4 MB cap), Turnstile server-side verification, per-IP and per-workspace quotas, HTTP-only session cookies (only the SHA-256 hash stored), and ephemeral HMAC-signed tokens for anonymous share links.

## Quick start

**Prerequisites:** Rust (stable), [Bun](https://bun.sh), Node 20+ for the skills tooling.

```bash
git clone https://github.com/NobinKhan/productmend.git
cd productmend

# 1. Agent skills / tooling (optional, for contributors)
bash scripts/bootstrap-skills.sh

# 2. Backend
cd backend
cp ../.env.example .env          # set FIREWORKS_API_KEY (and TURNSTILE_SECRET in prod)
cargo run                        # http://localhost:8080

# 3. Frontend (new terminal)
cd frontend
bun install
bun run dev                      # http://localhost:5173
```

Development defaults: `APP_ENV=development` bypasses Turnstile (documented always-pass test key), the database is a local Turso file (`productmend.db`), and free audits are limited to 2 per IP per hour.

**Environment** — see [`.env.example`](.env.example): `DATABASE_PATH`, optional `TURSO_REMOTE_URL` / `TURSO_AUTH_TOKEN` for Turso cloud sync, `FRONTEND_ORIGIN`, `FIREWORKS_API_KEY`, `FIREWORKS_MODEL`, `TURNSTILE_SECRET`, `EPHEMERAL_TOKEN_SECRET`, `FREE_AUDITS_PER_HOUR`.

## API

| Method | Path | Notes |
|---|---|---|
| `GET` | `/api/v1/health` | Liveness + database ping |
| `POST` | `/api/v1/auth/register` \| `/login` \| `/logout` | Session cookie; register creates a personal workspace |
| `GET` | `/api/v1/auth/me` | User, workspaces, active workspace, role |
| `GET` | `/api/v1/workspaces` · `POST /switch` | List and switch the active workspace |
| `GET/POST` | `/api/v1/workspaces/members` · `PATCH /members/{user_id}` | Team management (RBAC) |
| `POST` | `/api/v1/audits/free` | Turnstile + IP rate-limited, SSE stream |
| `POST` | `/api/v1/audits` | Authenticated workspace audit, SSE stream, quota-enforced |
| `GET` | `/api/v1/audits` · `/audits/{id}` · `DELETE /audits/{id}` | History and CRUD (workspace-scoped) |
| `POST/DELETE` | `/api/v1/audits/{id}/share` | Create / revoke a public link |
| `GET` | `/api/v1/public/reports/{token}` | Sanitized read-only report (no workspace data) |

SSE events: `step` (fetching → checking SEO & GEO → finding leaks → rewriting) then `result` with the full audit, or `error`.

## Quality gates

```bash
cd backend && cargo fmt -- --check && cargo clippy --all-targets --all-features && cargo test
cd frontend && bun run typecheck && bun run build && npx impeccable detect src/
```

The backend ships 30 tests covering SSRF blocking (loopback/metadata/CGNAT/IPv6-mapped), the extractor against real-store markup patterns, RBAC, password hashing, ephemeral tokens, and the rate limiter.

## Design

The interface is a **quality-control inspection sheet**: paper sheets on a desk, carbon-copy header bands, ruled rows, numbered sections, rubber stamps (FAIL red / PASS green) and monospaced measurements. Tokens, components and rules live in [`DESIGN.md`](DESIGN.md).

## Docs

- [`PRODUCT.md`](PRODUCT.md) — users, positioning, principles, constraints
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — monorepo layout, schema, RBAC, security checklist
- [`DESIGN.md`](DESIGN.md) — the visual system
- [`docs/CRO_GEO_RUBRIC.md`](docs/CRO_GEO_RUBRIC.md) — the deterministic + LLM evaluation rubric
- [`docs/BUILD_PLAN.md`](docs/BUILD_PLAN.md) — build schedule

## Built with

Rust · Axum · Turso (Rust-native) · SolidJS 2 · Tailwind CSS v4 · Vite · Cloudflare Turnstile · Fireworks open-weight models.

Built for the **Fireworks Ultra-fast Buildathon** (Dec 2026, open-weight track).

## License

All Rights Reserved — commercial use is restricted. See [`LICENSE`](LICENSE).
