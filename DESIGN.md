# DESIGN.md — ProductMend Visual System & Anti-Slop Rules

## 1. Visual Direction
**Editorial Commerce Workbench** — crisp, high-contrast, trustworthy, and fast. Inspired by high-craft modern developer/commerce tools (Linear, Stripe Docs, Raycast light mode). Built for store owners and agencies who want clarity, not flashy AI gimmicks.

## 2. Strict Anti-Slop Prohibitions (Enforced by `impeccable`)
- **NO** purple/indigo/pink AI gradients, neon glow borders, or decorative glassmorphism.
- **NO** generic 3-column feature grids with identical pastel icon boxes.
- **NO** tiny ALL-CAPS eyebrow labels above every heading.
- **NO** "card inside card inside card" nesting.
- **NO** emojis used as UI icons (use crisp 16–20px Lucide/Tabler SVG icons with consistent 1.75px stroke).
- **NO** raw LLM-generated HTML injected into the DOM (`innerHTML` is forbidden).

## 3. Design Tokens
### Colors (WCAG AA >= 4.5:1 Verified)
- `--bg-canvas`: `#FAFAF8` (warm off-white page background)
- `--bg-surface`: `#FFFFFF` (primary cards & workspace panels)
- `--bg-subtle`: `#F3F4F6` (code blocks, muted panels, hover fills)
- `--border-hairline`: `#E5E7EB` (1px crisp structural dividers)
- `--border-strong`: `#D1D5DB` (inputs, interactive hover borders)
- `--text-primary`: `#111315` (headings, primary copy)
- `--text-secondary`: `#4B5563` (supporting descriptions, labels)
- `--text-muted`: `#6B7280` (timestamps, hints)
- `--accent-primary`: `#0E7C5B` (deep commerce emerald — primary CTAs, "After" improvements, high scores)
- `--accent-primary-hover`: `#0A6247`
- `--accent-soft`: `#ECFDF5` (emerald tint for "After" badges / positive deltas)
- `--status-warn`: `#B45309` / tint `#FFFBEB` (medium issues, scores 50–74)
- `--status-danger`: `#C81E1E` / tint `#FEF2F2` (critical conversion leaks, scores < 50)

### Typography
- **Display & UI Sans:** `Plus Jakarta Sans` (fallback `Inter`, system-ui)
  - H1: `clamp(2rem, 4vw, 3rem)`, weight `700`, tracking `-0.025em`, line-height `1.12`
  - H2: `1.5rem`, weight `650`, tracking `-0.02em`
  - Body: `0.9375rem` (15px), line-height `1.6`, max measure `65ch`
- **Monospace (Scores, URLs, JSON-LD, Metrics):** `JetBrains Mono` (`tabular-nums` on all numeric scores)

### Spacing, Radius & Motion
- Spacing scale: `4, 8, 12, 16, 24, 32, 48, 64px` (macro section spacing >= 48px; card padding 20–24px).
- Border radius: `6px` (buttons/inputs), `10px` (cards/panels), `9999px` (pills/badges).
- Interactive targets: minimum `44x44px` on mobile touch controls; visible `2px solid #0E7C5B` keyboard `:focus-visible` ring.
- Motion: subtle 150ms ease-out transitions; respect `@media (prefers-reduced-motion: reduce)`.

## 4. Core Reusable Primitives (`frontend/src/components/ui/`)
Build ONLY these 8 primitives first and compose every screen from them:
1. `Button` (`primary | secondary | ghost | danger`, `sm | md | lg`, loading state)
2. `Card` (clean surface + 1px hairline border, optional header/footer slots)
3. `Badge` (`success | warn | danger | neutral`)
4. `ScoreBar` (0–100 numeric score in `tabular-nums` + crisp horizontal bar)
5. `Tabs` (keyboard-accessible arrow navigation; use `@ui-sdk/solid` if compatible with Solid 2, else native Solid 2 ARIA tabs)
6. `CopyBlock` (monospace preview + one-click Copy button with "Copied" confirmation)
7. `Modal` (focus trap, Escape to close, focus restoration)
8. `Alert` (inline error/warning/info banner with clear action)

## 5. Signature Component: Before vs. After Product Preview
- Split-pane on desktop (`>= 1024px`), clean tab toggle (`Before` / `After`) on mobile.
- **Before Pane:** Displays the scraped original title, price, image, raw description excerpt, and red callout badges highlighting detected leaks.
- **After Pane:** Renders the **same real product image and price** inside a high-converting ProductMend layout: benefit-led title, emerald trust/shipping strip near a high-contrast CTA button, scannable benefit bullets, and collapsible buyer FAQs—purely driven by typed JSON fields.
