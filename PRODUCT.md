# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Primary:** Shopify, WooCommerce and custom e-commerce merchants losing paid ad traffic to
  weak supplier-copied product descriptions, missing trust signals, and product pages that are
  invisible to Google and AI search.
- **Secondary:** e-commerce CRO and SEO agencies auditing multiple client stores from one
  multi-tenant workspace and sharing clean, client-ready audit links (`/r/:public_token`).

Their job: find out, quickly and credibly, why a product page is not converting and what to
change — without a 60-second checklist tool or a manual audit.

## Product Purpose

ProductMend turns any live e-commerce product page URL into a scored CRO, SEO and AI-search
(GEO) audit plus an instant visual "Before vs. After" rewritten product page and a copy-paste
schema/HTML kit, in roughly ten seconds.

Success means a merchant can paste a URL, understand the biggest revenue leak in plain English,
and ship a better page the same session — and an agency can do that repeatedly per client and
hand over a clean public report link.

## Positioning

Existing tools (e.g. RankCart.io, generic SEO checkers) take about a minute and return passive
checklists. ProductMend's mechanism is different in four ways a checklist tool cannot copy:

1. **Zero-signup instant value:** paste any live product URL (Turnstile-protected) → live SSE
   progress → full results in about ten seconds.
2. **A real Before vs. After product preview:** renders the store's *actual* scraped product
   image and price inside a clean, high-converting layout built from typed components — never
   raw LLM HTML.
3. **A one-click ship kit:** copy rewritten title/bullets/description/FAQs, a ready-to-paste
   HTML/Tailwind section, and validated `schema.org/Product` + `FAQPage` JSON-LD.
4. **True multi-tenant SaaS:** saved audits inside a team workspace, roles
   (owner/admin/member/viewer), and revocable read-only public share links.

## Operating Context

- Merchants work from their live storefront and ad dashboards; they have the product URL at hand
  and judge the output against their own page.
- Agencies run audits for multiple client stores, switch workspaces, and send clients a public
  report link rather than workspace access.
- The product is built and judged during the Fireworks Ultra-fast Buildathon (Dec 14–20, 2026),
  using Fireworks Nexus for the build and open-weight models at runtime; judges exercise the live
  URL and the public share view.
- Product pages vary widely: many Shopify pages exceed the 2 MB fetch cap, so a "paste HTML"
  fallback exists for stores that block scrapers or serve oversized pages.

## Capabilities and Constraints

**Core flows (MVP scope)**

1. **Anonymous free audit (`/`):** paste product URL (or paste HTML fallback), complete the
   Cloudflare Turnstile check, watch live SSE steps (Fetching page → Checking SEO & GEO →
   Finding conversion leaks → Rewriting product page), view the scored report, Before/After
   preview and copy/export tabs. Rate-limited per IP (2 free audits/hour by default).
2. **Authenticated workspace (`/app`):** sign in with email/password (Argon2id), auto-created
   personal workspace (owner role), saved audit history, re-runs, and revocable public share
   links; invite teammates and assign RBAC roles.
3. **Public read-only share view (`/r/:public_token`):** clean branded report exposing zero
   workspace IDs, emails, or internal records.

**Constraints**

- **Open-weight models only** (Buildathon track): the LLM runs via Fireworks' OpenAI-compatible
  API with strict structured JSON output; technical scores come from the deterministic extractor.
- **Scores are deterministic:** the LLM rewrites copy and writes leaks, but scores and evidence
  derive from extracted page facts (see `docs/CRO_GEO_RUBRIC.md`).
- **Anonymous audit protection:** Turnstile server-side verification, per-IP rate limiting, and
  workspace monthly quotas by plan.
- **Fetch safety:** SSRF-validated, IP-pinned fetching with an 8s connect timeout and a 2 MB
  response cap; oversized pages are rejected with a clean error and the paste-HTML path.
- **Anonymous share links are ephemeral** (HMAC-signed, 24h expiry) because the `audit_shares`
  schema requires a workspace and user; workspace links are DB-backed and revocable.
- **Deployment (judging target):** frontend static build on **Cloudflare Pages**, Rust API and
  Turso database on a **VPS** behind HTTPS.
- **Undecided:** pricing and plan tiers (the schema supports `free | starter | growth | agency`
  with a monthly audit limit, but no pricing is committed); the exact set of real store URLs used
  for testing and the demo; production Turnstile site/secret keys.

## Brand Commitments

- **Name:** ProductMend.
- **Voice:** clarity, not flashy AI gimmicks — plain-English diagnoses, concrete fixes, no hype,
  no invented discounts, ratings, awards, or review counts.
- **Visual direction** lives in `DESIGN.md` ("The Inspection Sheet": the audit drawn as a
  quality-control form on paper — carbon bands, ruled rows, rubber stamps) and is binding for new
  work; this document does not restate it.

## Evidence on Hand

- **Live store URLs plus before/after screenshots** are planned for the demo and submission
  (Day 4 of `docs/BUILD_PLAN.md` tests 10–15 real Shopify/WooCommerce/Magento/custom pages).
- A seeded fixture audit (Aurora Desk Lamp) exists in the local database for UI verification
  while the Fireworks key is absent.
- The Fireworks Nexus dashboard screenshot (redacted) and a 2–3 minute demo video are required
  submission deliverables.
- **Absences:** no customer testimonials, case studies, press, or benchmarks exist yet — future
  work must not fabricate them.

## Product Principles

1. **Deterministic scores, honest evidence.** Scores and leak evidence must come from measured
   page facts; the model never invents ratings, claims, or numbers.
2. **First value without sign-up.** An anonymous visitor gets a complete audit in roughly ten
   seconds (a target, not a hard limit) before any account exists.
3. **Strict tenant isolation.** Workspace data, share links, and RBAC never cross tenants; public
   reports expose no internal identifiers.
4. **Open-weight only.** Every runtime model is an open-weight model served by Fireworks.

## Accessibility & Inclusion

- WCAG AA contrast (≥4.5:1 body, ≥3:1 large text) on all shipped surfaces.
- Visible 2px keyboard focus rings; 44×44px minimum touch targets on mobile controls.
- Motion respects `prefers-reduced-motion`; content is fully usable with keyboard only.
- Public report links are readable without an account and without workspace chrome.

## Buildathon Submission Requirements (Dec 14–20, 2026)

- **Track:** Startup Track ($16,000 1st prize) — Open-weight only stream (`Nexus Auto`).
- **Submission deadline:** Sunday, Dec 20, 11:59 PM PT = Monday, Dec 21, 2026, 07:59 UTC
  (1:59 PM Dhaka).
- **Required deliverables:** public GitHub repository with the commercial-restricted
  `All Rights Reserved` LICENSE; a live working URL available to judges; a redacted Fireworks
  Nexus dashboard screenshot (models, usage/spend, estimated savings — no keys or billing PII);
  and a 2–3 minute demo video running a real e-commerce product URL live and stating verbatim
  "My favorite feature about Fireworks Nexus is…" with a concrete ProductMend example.
