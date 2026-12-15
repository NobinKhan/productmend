# AGENTS.md — Engineering, Anti-Slop & Verification Contract

## 1. Required Agent Skills & Tools (Install Before Coding)
Run `bash scripts/bootstrap-skills.sh` or execute each command individually from the repository root:

```bash
# 1. SolidJS v2 rules (prevents React / Solid 1.x reflexes)
npx skills add khmm12/solidjs-v2-skills

# 2. Impeccable anti-slop UI skill + post-edit design hook (accept the hook!)
npx impeccable install

# 3. Vercel Web Interface Guidelines (UX / a11y / keyboard / form audit)
npx skills add https://github.com/vercel-labs/agent-skills --skill web-design-guidelines

# 4. Vercel UI SDK skill (headless ARIA behaviors; verify @ui-sdk/solid with solid-js@2.x)
npx skills@latest add vercel-labs/ui --skill ui-sdk

# 5. Vercel Agent Browser CLI (scripted E2E, console/errors, a11y verification)
npm install -g agent-browser && agent-browser install
npx skills add vercel-labs/agent-browser
```

After installation:
- Run `/impeccable init` once to register `PRODUCT.md` and `DESIGN.md`.
- Before first `agent-browser` use, run `agent-browser skills get core` and follow it.
- Use the locally installed **`opencode` browse MCP** as the default fast browser for reading live official documentation and inspecting `localhost` pages; use `agent-browser` CLI for scripted E2E assertions, `console`/`errors` dumps, and `a11y` checks.

## 2. Live-Documentation Verification Rule (Anti-Stale-Training Protocol)
AI training data lags behind 2026 libraries. **Before adding any dependency or calling its API**, fetch live docs/crates/npm pages via browse MCP or `agent-browser`:
1. **Turso-Rust (`turso` crate — NOT legacy `libsql`):** Verify the exact current `turso` crate version, `Builder` / `Database` / `Connection` async API, and parameter binding syntax on crates.io / GitHub (`tursodatabase/turso`).
2. **SolidJS v2 (`solid-js@2.x` & `@solidjs/web@2.x`):** Verify current 2.x reactivity, async resources/memos, and Vite plugin config; strictly obey `solidjs-v2-skills`.
3. **Vercel UI SDK (`@ui-sdk/core`, `@ui-sdk/solid`):** Test install alongside `solid-js@2.x` in Day 1 setup. If peer deps or Solid 2 reactivity conflict, do NOT hack around it—remove `@ui-sdk/solid` cleanly and build typed SolidJS v2 primitives with full ARIA + keyboard support directly.
4. **Rust Backend (`axum`, `tokio`, `reqwest`, `scraper`, `schemars`):** Pin current stable crate versions from crates.io; never guess deprecated Axum 0.6/0.7 syntax if using Axum 0.8+.
5. **Tailwind CSS v4 & Fireworks OpenAI-Compatible API:** Verify live Tailwind v4 Vite setup and Fireworks open-weight model IDs + structured JSON output (`response_format`) parameters before coding.

## 3. Anti-Duplication & Clean Architecture Rules
- **Single Source of Truth for Data Models:**
  - Backend domain structs live ONLY in `backend/src/domain/`.
  - Database queries live ONLY in `backend/src/db/repos/`. Route handlers MUST NEVER write raw SQL.
  - Auth & RBAC enforcement lives ONLY in `backend/src/auth/` (central Axum extractor `TenantContext` + `require_permission`). Never scatter `if role == "admin"` checks in handlers.
  - Frontend API response/request types live ONLY in `frontend/src/types/api.ts`, mirroring backend DTOs 1-to-1.
  - Frontend HTTP/SSE calls live ONLY in `frontend/src/lib/api.ts`. Components MUST NEVER call raw `fetch()`.
- **Reusable UI Primitives Only:**
  - Build the 8 core primitives in `frontend/src/components/ui/` first (see `DESIGN.md`).
  - Feature pages (`Landing`, `AuditWorkspace`, `ReportView`, `WorkspaceSettings`) MUST compose these primitives—no copy-pasted button/card/tab markup.
- **No Unnecessary Files or Speculative Abstractions:** Keep modules lean, readable, and strictly scoped to `PRODUCT.md`.

## 4. Mandatory Quality Gates (Run Before Marking Any Task Done)

### Backend Gate (Rust)
```bash
cd backend
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

### Frontend Gate (SolidJS v2 + Anti-Slop)
```bash
cd frontend
bun run typecheck          # tsc --noEmit (strict: true, noUnusedLocals, noUncheckedIndexedAccess)
bun run build
npx impeccable detect src/ # Must pass with zero AI-slop errors
```

### Pre-Merge UX & Browser Verification Gate
1. Run Vercel's `/web-design-guidelines` review on modified UI files and fix every reported `file:line` issue.
2. Start backend + frontend locally and verify real user flows via `opencode` browse MCP or `agent-browser`:
   - `agent-browser open http://localhost:5173`
   - `agent-browser errors` (must be empty)
   - `agent-browser console` (zero runtime warnings/errors)
   - `agent-browser a11y` (verify heading hierarchy, labels, keyboard focus)
