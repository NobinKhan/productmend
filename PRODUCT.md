# PRODUCT.md — ProductMend

## 1. One-Line Pitch
**ProductMend** turns any live e-commerce product page URL into a **scored CRO, SEO & AI-Search (GEO) audit** plus an **instant visual "Before vs. After" rewritten product page** and copy-paste schema/HTML kit in ~10 seconds.

## 2. Target Users & Market Demand
- **Shopify, WooCommerce & custom e-commerce merchants** losing paid ad traffic to weak supplier-copied descriptions, missing trust signals, and invisible Google/AI-search product schema.
- **E-commerce CRO & SEO agencies** auditing multiple client stores from one multi-tenant workspace and sharing clean client-ready audit links (`/r/:public_token`).

## 3. Differentiator vs. Existing Tools
Existing tools (like RankCart.io or generic SEO checkers) take ~60 seconds and output passive checklists. **ProductMend** delivers:
1. **Zero-signup instant magic moment:** Paste any live product URL (protected by Cloudflare Turnstile) → live SSE progress stream → full results in ~10 seconds.
2. **Visual "Before vs. After" Product Page Preview:** Renders the store's **actual scraped product image and price** inside a clean, high-converting product layout (built with typed SolidJS v2 components—never raw LLM HTML).
3. **One-Click Ship Kit:** Copy rewritten title/bullets/description/FAQs, copy ready-to-paste HTML/Tailwind section, and copy validated `schema.org/Product` + `FAQPage` JSON-LD.
4. **True Multi-Tenant SaaS:** Sign in to save audits inside a team workspace, manage roles (Owner/Admin/Member/Viewer), and generate read-only public share links for clients.

## 4. Core User Flows (MVP Scope)
1. **Anonymous Free Audit (Landing Page `/`):**
   - Paste product URL (or toggle "Paste HTML/Text" fallback if a store blocks scrapers).
   - Complete invisible/managed Cloudflare Turnstile check → click **Audit & Fix Page**.
   - Watch live SSE steps: *Fetching page → Checking SEO & GEO → Finding conversion leaks → Rewriting product page*.
   - View full scored report + live Before/After preview + one-click Copy/Export tabs.
   - Rate-limited per IP (e.g., 2 free audits / hour) to protect Fireworks API credits.
2. **Authenticated Multi-Tenant Workspace (`/app`):**
   - Sign in with Email/Password (Argon2id) or Google OAuth → auto-creates a personal Workspace (`owner` role).
   - Run & save audits under the active workspace, view audit history, re-run audits to compare scores, and generate revocable public share links (`/r/:public_token`).
   - Invite teammates and assign RBAC roles (`owner`, `admin`, `member`, `viewer`).
3. **Public Read-Only Share View (`/r/:public_token`):**
   - Clean, branded read-only audit report for clients or Buildathon judges—exposes zero workspace IDs, emails, or internal records.

## 5. Fireworks Ultra-fast Buildathon Requirements (Dec 14–20, 2026)
- **Track:** Startup Track (\$16,000 1st prize) — **Open-weight only** stream (`Nexus Auto` open weights).
- **Build Window:** Fresh repository started Dec 15, 2026; all code built using **Fireworks Nexus** (`nexus claude`).
- **Submission Deadline:** Sunday, Dec 20 at 11:59 PM PT = **Monday, Dec 21, 2026 at 07:59 UTC (1:59 PM Dhaka time)**.
- **Required Deliverables on HackerSquad:**
  1. Public GitHub repository (with `All Rights Reserved` commercial-restricted `LICENSE`—see `LICENSE`).
  2. Live working URL accessible to judges throughout judging.
  3. Redacted Fireworks Nexus dashboard screenshot (models used, usage/spend, estimated savings—no API keys or billing PII).
  4. Demo video running a **real e-commerce product URL** live on screen and explicitly stating: *"My favorite feature about Fireworks Nexus is…"* with a concrete example from building ProductMend.
