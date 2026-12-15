# CLAUDE.md — ProductMend Agent Instructions

You are building **ProductMend**, a production-grade, multi-tenant e-commerce Product Page Conversion (CRO), SEO, and AI-Search (GEO) Auto-Fixer SaaS for the **Fireworks Ultra-fast Buildathon** (Dec 14–20, 2026).

## Mandatory Reading Order (Before Writing Any Code)
Read these files in full before creating or modifying source files:
1. `AGENTS.md` — Engineering guardrails, live-docs verification rule, anti-slop rules, and verification gates.
2. `PRODUCT.md` — Product scope, user flows, and Buildathon submission requirements.
3. `DESIGN.md` — Visual design tokens, typography, and reusable SolidJS v2 primitives.
4. `ARCHITECTURE.md` — Monorepo layout, Rust Axum + Turso-Rust schema, RBAC, SSRF/Turnstile security, and API contract.
5. `docs/CRO_GEO_RUBRIC.md` — Deterministic extractor checks and Fireworks LLM structured output rubric.
6. `docs/BUILD_PLAN.md` — 3-day build schedule (Dec 15–17) and 2-day test/polish schedule (Dec 18–20).

## Non-Negotiable Rules
- **Live Docs First (Never Trust Stale Training Data):** Before writing code against fast-moving packages (`solid-js@2.x`, `turso` Rust crate, `@ui-sdk/solid`, `axum`, Tailwind CSS v4, Cloudflare Turnstile, Fireworks API), use your installed browse MCP tool or `agent-browser` CLI to check the current official docs, crate/npm versions, and API signatures.
- **Bootstrap Tools & Skills First:** Run `scripts/bootstrap-skills.sh` (or install any missing skills/tools listed in `AGENTS.md`) before scaffolding the app, and verify `@ui-sdk/solid` compatibility with `solid-js@2.x`.
- **Zero Duplication:** One canonical Rust domain module (`backend/src/domain/`), one canonical Turso repository layer (`backend/src/db/`), one canonical RBAC middleware (`backend/src/auth/`), one canonical TypeScript API types file (`frontend/src/types/api.ts`), and one API client (`frontend/src/lib/api.ts`). Never duplicate types, queries, or `fetch()` calls across pages.
- **Zero Warnings:** A task is NOT complete until `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `tsc --noEmit`, and `npx impeccable detect src/` all pass with zero warnings/errors.
- **Browser Self-Verification:** After implementing any UI flow, inspect the live `localhost` app using the `opencode` browse MCP tool or `agent-browser` (`snapshot`, `console`, `errors`, `a11y`) before moving on.
- **Never Render Raw LLM HTML:** The LLM must return strict structured JSON only. Render the "Before vs. After" product page preview exclusively through typed SolidJS v2 components.
