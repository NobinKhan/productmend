# BUILD_PLAN.md — 3-Day Build + 2-Day Test & Polish Schedule

**Buildathon Deadline:** Monday, Dec 21, 2026 at 07:59 UTC (**1:59 PM Dhaka time**).
**Target:** Feature-complete & deployed live by **Thursday night (Dec 17)** so Friday–Sunday are purely testing, real-store verification, showcase, and demo video recording.

## Day 1 — Tue, Dec 15 (Setup, Security Core, Extractor & AI Pipeline)
- [ ] Initialize new public GitHub repo (`productmend`) with `LICENSE`, `CLAUDE.md`, `AGENTS.md`, `PRODUCT.md`, `DESIGN.md`, `ARCHITECTURE.md`, and `docs/`.
- [ ] Run `bash scripts/bootstrap-skills.sh` and `/impeccable init`.
- [ ] Launch Claude Code through **Fireworks Nexus** (`nexus claude`, **Open-weight only** + `Nexus Auto`).
- [ ] Check live docs via browse MCP for `turso` Rust crate, `axum`, `solid-js@2.x`, `@ui-sdk/solid`, and Fireworks open-weight model IDs.
- [ ] Scaffold `backend/` (Rust Axum + Turso-Rust migrations + unified `AppError` + `domain/` types).
- [ ] Implement `ssrf_fetch.rs`, `extractor.rs`, `fireworks.rs`, `turnstile.rs`, and `rate_limit.rs`.
- [ ] Verify `POST /api/v1/audits/free` end-to-end against 3 real Shopify/WooCommerce product URLs.
- [ ] **17:00 UTC (11:00 PM Dhaka):** Complete Day 1 Ultra-fast booster challenge on X/LinkedIn and submit before 23:00 UTC to unlock 8x speed.

## Day 2 — Wed, Dec 16 (Multi-Tenant Auth/RBAC + SolidJS v2 Frontend)
- [ ] Implement `auth/` (Argon2id register/login, HTTP-only sessions, `TenantContext` extractor, declarative RBAC middleware) and `workspaces` + `audit_shares` routes.
- [ ] Pass backend gate: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (including SSRF unit tests & cross-tenant isolation tests).
- [ ] Scaffold `frontend/` (SolidJS v2 + Tailwind v4 + `types/api.ts` + `lib/api.ts`).
- [ ] Build the 8 reusable UI primitives in `components/ui/` following `DESIGN.md`.
- [ ] Build `Landing.tsx` (URL input + Turnstile + "Paste HTML" fallback + live SSE progress) and `ReportView.tsx` (Score cards, Leaks list, **Before vs. After visual preview**, and 3 Copy/Export tabs).
- [ ] Run `npx impeccable detect src/` + `/web-design-guidelines` + `opencode` browse MCP / `agent-browser` check on `localhost`.

## Day 3 — Thu, Dec 17 (Workspace Dashboard, Hardening & Live Deploy)
- [ ] Build `Dashboard.tsx` (saved audits, workspace switcher, share-link toggle) and `Settings.tsx` (team members & RBAC role controls).
- [ ] Add clean empty/loading/error states and mobile responsive polish (verify 44px touch targets & Before/After mobile toggle).
- [ ] Run full backend + frontend zero-warning gates and `agent-browser` `errors`/`console`/`a11y` verification.
- [ ] Deploy live (Rust binary + Turso DB + SolidJS build behind Caddy HTTPS on VPS or Cloudflare Pages + VPS API).
- [ ] Smoke-test live production URL with Cloudflare Turnstile enabled.

## Day 4 — Fri, Dec 18 (Real-Store Testing & Prototype Showcase)
- [ ] Test 10–15 real e-commerce product pages (Shopify, WooCommerce, Magento, custom stores) and fix any scraper/parser edge cases.
- [ ] Share live prototype in the Dec 18 Fireworks Buildathon showcase on Discord.

## Day 5 — Sat–Sun, Dec 19–20 (Polish, Proof & Final Submission)
- [ ] Verify all public links, GitHub README, and `LICENSE` (All Rights Reserved).
- [ ] Capture **redacted Fireworks Nexus dashboard screenshot** (models, usage/spend, estimated savings; hide billing/keys).
- [ ] Record a tight 2–3 minute demo video:
  1. State the problem for e-commerce store owners.
  2. Paste a real product URL live on screen and show the Before vs. After transformation + JSON-LD export + multi-tenant workspace share link.
  3. Walk through how you built it with Fireworks Nexus (`Open-weight only`).
  4. Say verbatim: *"My favorite feature about Fireworks Nexus is…"* followed by a concrete example from building ProductMend.
- [ ] Submit on HackerSquad **by Sunday night** (well ahead of Mon, Dec 21 07:59 UTC / 1:59 PM Dhaka).
