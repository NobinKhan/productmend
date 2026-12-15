---
name: ProductMend
description: CRO, SEO and AI-search audits for e-commerce product pages — a precise merchant workbench, not a marketing page.
colors:
  canvas: "#FAFAF8"
  surface: "#FFFFFF"
  subtle: "#F3F4F6"
  hairline: "#E5E7EB"
  border-strong: "#D1D5DB"
  ink: "#111315"
  ink-secondary: "#4B5563"
  ink-muted: "#5C6371"
  emerald: "#0E7C5B"
  emerald-deep: "#0A6247"
  emerald-soft: "#ECFDF5"
  amber: "#B45309"
  amber-soft: "#FFFBEB"
  crimson: "#C81E1E"
  crimson-soft: "#FEF2F2"
typography:
  display:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, sans-serif"
    fontSize: "clamp(2.25rem, 4.5vw, 3.25rem)"
    fontWeight: 800
    lineHeight: 1.08
    letterSpacing: "-0.035em"
  headline:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 700
    lineHeight: 1.3
    letterSpacing: "-0.02em"
  body:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.6
    letterSpacing: "0em"
  body-sm:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "Plus Jakarta Sans, Inter, system-ui, sans-serif"
    fontSize: "0.6875rem"
    fontWeight: 600
    letterSpacing: "0.08em"
  mono:
    fontFamily: "JetBrains Mono, ui-monospace, SFMono-Regular, monospace"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.7
rounded:
  button: "6px"
  card: "10px"
  pill: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  xl: "32px"
  2xl: "48px"
  3xl: "64px"
components:
  button-primary:
    backgroundColor: "{colors.emerald}"
    textColor: "{colors.surface}"
    rounded: "{rounded.button}"
    padding: "0 20px"
    height: "48px"
    typography: "{typography.body-sm}"
  button-primary-hover:
    backgroundColor: "{colors.emerald-deep}"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    padding: "0 16px"
    height: "44px"
    typography: "{typography.body-sm}"
  card:
    backgroundColor: "{colors.surface}"
    rounded: "{rounded.card}"
    padding: "20px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.button}"
    padding: "0 14px"
    height: "48px"
  badge:
    backgroundColor: "{colors.subtle}"
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.pill}"
    padding: "2px 8px"
    typography: "{typography.label}"
---

# Design System: ProductMend

## Overview

**Creative North Star: "The Merchant's Workbench"**

ProductMend is a precise instrument on a merchant's desk, not a marketing page wearing a
dashboard costume. The visitor arrives with a live product URL and a revenue question; the
surface exists to answer it quickly, cite the evidence, and hand back something they can ship.
Crisp, high-contrast, trustworthy and fast — closer to Linear, Stripe Docs and Raycast in light
mode than to an analytics product.

The visual world is editorial: a strong display headline, a restrained neutral canvas, one deep
commerce emerald reserved for actions and improvement, and monospace used strictly where numbers
and markup are the content. Every screen is composed from a small set of typed primitives, so the
workbench stays legible as it grows (landing → report → workspace → settings).

Confirmed visual rejections (from the product owner): purple/indigo/pink AI gradients, neon glow
borders, decorative glassmorphism, generic pastel feature grids, ALL-CAPS eyebrow labels above
headings, card-inside-card nesting, emoji as icons, and raw LLM HTML injected into the DOM.

**Key Characteristics:**

- Warm off-white canvas, white surfaces, hairline structure — depth from tone, not shadows.
- One accent (deep commerce emerald) for actions, "After" improvements, and high scores.
- Display type carries the voice; data is monospace and tabular; labels are small, tracked caps.
- Calm 150ms transitions and a single authored entrance; nothing else moves.

## Colors

A warm, paper-like neutral field with one decisive commerce emerald and two honest status hues.

### Primary

- **Commerce Emerald** (#0E7C5B): primary CTAs, active tab underlines, "After" improvements,
  high scores, success states. Hover deepens to **Emerald Deep** (#0A6247); tinted surfaces use
  **Emerald Soft** (#ECFDF5) with emerald text.

### Neutral

- **Warm Canvas** (#FAFAF8): page background for every surface.
- **Surface White** (#FFFFFF): cards, inputs, panels, dialogs.
- **Muted Field** (#F3F4F6): code blocks, evidence quotes, inset panels, hover fills.
- **Hairline** (#E5E7EB): 1px structural dividers and card borders; **Strong Border** (#D1D5DB)
  for inputs and interactive hover borders.
- **Ink** (#111315): headings and primary copy. **Ink Secondary** (#4B5563): supporting copy.
  **Ink Muted** (#5C6371): timestamps, hints, labels — darkened from #6B7280 so muted text clears
  WCAG AA on the muted field as well as on white.

### Status

- **Amber** (#B45309 on #FFFBEB): medium issues and scores 50–74.
- **Crimson** (#C81E1E on #FEF2F2): critical conversion leaks and scores below 50.

### Named Rules

**The One Accent Rule.** Emerald means "act" or "improved". It never decorates a heading, a
neutral icon, or a container that is not actionable.

**The Tone-Not-Shadow Rule.** Separate layers with the neutral ramp and hairline borders first;
shadows are reserved for floating or elevated surfaces only.

## Typography

**Display / Body / Label-Mono Fonts:** Plus Jakarta Sans (fallback Inter, system-ui) for every
role that speaks; JetBrains Mono for scores, prices, URLs, evidence and JSON-LD. The pairing is
editorial-plus-instrument: warm geometric sans for voice, strict mono for measurement.

### Hierarchy

- **Display** (800, clamp 2.25–3.25rem, 1.08 line-height, -0.035em tracking): one per page —
  the landing promise or the report title.
- **Headline** (700, 17px, 1.3, -0.02em): card and section headings.
- **Body** (400, 15px, 1.6): primary prose, measure capped at ~74 characters (30rem).
- **Body Small** (400, 13px, 1.6): secondary prose, evidence captions, in-panel copy; measures
  capped at ~75 characters (26rem).
- **Label** (600, 11px, 0.08em tracking, uppercase): functional micro-labels only (field labels,
  evidence captions, badge text) — never an eyebrow above a heading.
- **Mono** (400, 12px, 1.7): scores, prices, URLs, timestamps, code and JSON-LD, with
  `font-variant-numeric: tabular-nums` on every number.

## Layout

- **Container:** centered, max-width 72rem (6xl), 16px side gutters on mobile and 24px from
  `sm` up; page padding 32px vertical (40px from `sm`).
- **Rhythm:** 4/8/12/16/24/32/48/64px scale. Groups sit at 8–12px, card padding 16–20px, macro
  sections 40–64px apart; more space above a heading than below it.
- **Split surfaces:** the Before/After preview is a two-column grid from 1024px, a tab toggle
  below it; panes align to the top so unequal content never stretches a card.
- **Grids:** score bars and meta rows collapse to one column under `sm`; nothing overflows
  horizontally at 390px.
- **Touch:** interactive controls are at least 44×44px on mobile.

## Elevation & Depth

Flat by default: canvas → surface → muted field, separated by 1px hairlines. Only two shadow
tokens exist, both offset with soft blur (no zero-offset halos, no colored glow):

- **Panel** — floating surfaces: dialogs, the skip link, elevated cards on scroll.
- **Field** — resting controls: inputs and buttons that sit on the surface.

### Shadow Vocabulary

- `--shadow-panel`: `0 1px 2px rgb(17 19 21 / 0.04), 0 10px 28px -14px rgb(17 19 21 / 0.14)` —
  dialogs, popovers, skip link.
- `--shadow-field`: `0 1px 2px rgb(17 19 21 / 0.05)` — buttons and inputs at rest.

## Shapes

- **Buttons and inputs:** gently rounded (6px), full-height 44–48px, 1px strong border on
  secondary controls.
- **Cards and panels:** 10px radius with a 1px hairline border; never nested inside another card.
- **Pills:** badges and tags are fully rounded (9999px) with 11px tracked caps.
- **Dividers over boxes:** lists (leaks, FAQs, evidence) are separated with hairlines and tinted
  fields rather than a stack of rounded boxes.
- **Icons:** authored SVG only, 1.75px stroke, 14–20px, `currentColor`; no emoji, no icon fonts.

## Components

Every screen composes these typed primitives from `frontend/src/components/ui/`; feature pages
never copy their markup.

- **Button** — primary (emerald, white text, 48px), secondary (white, strong border, 44px), ghost
  (text-only, hover fill), danger (crimson). Built on `@ui-sdk/solid/button`: returns a Promise to
  stay pending, keeps focus while pending, announces slow actions; hover deepens the fill, active
  nudges 1px, disabled drops to 55% opacity and never translates.
- **Card** — white surface, hairline border, optional header/footer slots; header carries a
  headline, footer a quiet action row.
- **Badge** — pill with tinted background and matching text: success (emerald soft), warn (amber
  soft), danger (crimson soft), neutral (muted field).
- **ScoreBar** — label, hint, tabular mono value and a 2px-tall rounded track; the fill and number
  take emerald ≥75, amber 50–74, crimson below 50; exposed as `role="meter"`.
- **Tabs** — `@ui-sdk/solid/tabs`; 44px minimum height, 2px emerald underline on the selected tab,
  arrow/Home/End keyboard navigation, transparent hover state otherwise.
- **CopyBlock** — inset muted panel with an 11px tracked label, a copy button that confirms with a
  check and "Copied" for two seconds, and a monospace body capped at 78 characters.
- **Modal** — native `<dialog>`: focus trap, Escape to close, focus restoration, panel shadow.
- **Alert** — inline banner (error/warning/info/success) with a tinted background, matching
  border and text, 1.75px icon and an optional action.

### Signature Component: Before vs. After

Split pane from 1024px, tab toggle on mobile. Both panes render the **same real product image and
price** from typed JSON — never LLM HTML.

- **Before** — the live page: original title, price, description excerpt, and the detected leaks
  as crimson alert rows; badge "Live page".
- **After** — the rewritten page: benefit-led headline, one-sentence subheadline, prominent mono
  price, a stacked emerald-soft trust strip with check icons, a full-width emerald CTA, check-led
  benefit bullets, two short paragraphs, and buyer FAQs in an `@ui-sdk/solid/accordion`; badge
  "Optimized".
- Images keep a fixed 176px height with `object-cover` and fall back to a muted field with a
  labelled icon when the URL fails — no broken-image boxes.

## Do's and Don'ts

### Do:

- **Do** reserve emerald for actions and improvement; use the neutral ramp for everything else.
- **Do** use JetBrains Mono with tabular numerals for scores, prices, URLs, evidence and JSON-LD.
- **Do** separate surfaces with hairlines and the muted field before reaching for a shadow.
- **Do** compose screens from the eight primitives; add a new primitive only when two pages need it.
- **Do** cap prose at ~74 characters (30rem for 15px, 26rem for 13px) and keep labels at 11px or
  larger.
- **Do** show real states: loading, empty, error, disabled, focus-visible (2px emerald ring).
- **Do** respect `prefers-reduced-motion`; the only authored motion is a 260ms rise-in on results.

### Don't:

- **Don't** use purple/indigo/pink AI gradients, neon glow borders, or decorative glassmorphism.
- **Don't** build generic three-column feature grids with identical pastel icon boxes.
- **Don't** put a tiny ALL-CAPS eyebrow label above a heading.
- **Don't** nest a card inside a card, or a one-sided accent bar down a rounded box.
- **Don't** use emoji or unicode glyphs as UI icons; draw a 1.75px SVG in the same family.
- **Don't** inject raw LLM HTML into the DOM; `innerHTML` is forbidden — render typed fields only.
- **Don't** use monospace as a "technical" costume for prose, or gradients as text fills.
