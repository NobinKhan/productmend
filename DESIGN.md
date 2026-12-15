---
name: ProductMend
description: CRO, SEO and AI-search inspection for e-commerce product pages, drawn as a quality-control sheet.
colors:
  paper: "#FBFBF7"
  desk: "#E2E3E3"
  carbon: "#E8EDF2"
  rule: "#C9D2DA"
  rule-strong: "#8E9AA6"
  ink: "#1B2430"
  ink-secondary: "#41505F"
  ink-muted: "#51606E"
  stamp-red: "#B3261B"
  stamp-red-soft: "#F7E9E7"
  pass: "#0E7C5B"
  pass-soft: "#E7F3EE"
  blue-black: "#243B57"
typography:
  display:
    fontFamily: "Archivo, Plus Jakarta Sans, system-ui, sans-serif"
    fontSize: "clamp(2.25rem, 4.5vw, 3.25rem)"
    fontWeight: 800
    lineHeight: 0.98
    letterSpacing: "-0.02em"
  headline:
    fontFamily: "Archivo, Plus Jakarta Sans, system-ui, sans-serif"
    fontSize: "1.0625rem"
    fontWeight: 700
    lineHeight: 1.3
  body:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "0.9375rem"
    fontWeight: 400
    lineHeight: 1.6
  body-sm:
    fontFamily: "Inter, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.6
  label:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontSize: "0.75rem"
    fontWeight: 600
    letterSpacing: "0.12em"
  mono:
    fontFamily: "JetBrains Mono, ui-monospace, monospace"
    fontSize: "0.75rem"
    fontWeight: 400
    lineHeight: 1.7
rounded:
  form: "2px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "24px"
  xl: "32px"
  2xl: "48px"
components:
  button-primary:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.paper}"
    rounded: "{rounded.form}"
    padding: "0 20px"
    height: "44px"
    typography: "{typography.label}"
  button-primary-hover:
    backgroundColor: "{colors.blue-black}"
  button-secondary:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.form}"
    padding: "0 16px"
    height: "40px"
    typography: "{typography.label}"
  card:
    backgroundColor: "{colors.paper}"
    rounded: "{rounded.form}"
    padding: "16px"
  input:
    backgroundColor: "{colors.paper}"
    textColor: "{colors.ink}"
    rounded: "{rounded.form}"
    padding: "0 12px"
    height: "44px"
  badge:
    backgroundColor: "{colors.carbon}"
    textColor: "{colors.ink-secondary}"
    rounded: "{rounded.form}"
    padding: "2px 6px"
    typography: "{typography.label}"
---

# Design System: ProductMend

## Overview

**Creative North Star: "The Inspection Sheet"**

ProductMend is a quality-control inspector for product pages, and the interface is the paperwork
that inspector files. A live URL is submitted like a sample; the page is measured against named
checks; a verdict is stamped; failed checks are ruled out in a table with the measurement and the
correction side by side; the corrected page is attached with the schema kit.

The world is paper stock on a desk: a cool neutral desk ground, warm paper sheets, carbon-copy
header bands, ink rules, rubber stamps in two colours, checkbox grids, and monospaced measurements.
It is dense, honest and slightly bureaucratic on purpose — the product's promise is measured
evidence, not vibes.

**Key Characteristics:**

- Paper sheets with hairline rules on a neutral desk; no shadows except the sheet's own lift.
- Two stamp colours only: stamp red for FAIL, pass green for PASS/improved. Ink carries structure.
- Monospaced labels and measurements in tracked caps; Archivo carries display and headings.
- Sections are numbered form sections (1 Verdict · 2 Failed checks · 3 Submitted vs. corrected ·
  4 Attachments · 5 Distribution), and every report ends with an inspector line.

## Colors

Paper, carbon and ink, with two rubber-stamp accents.

### Primary

- **Ink** (#1B2430): body copy, rules, primary buttons, the mark.
- **Blue-black** (#243B57): links, focus rings, hover on primary actions, passing meters.
- **Stamp red** (#B3261B on #F7E9E7): FAIL stamps, rejected checks, critical severity.
- **Pass green** (#0E7C5B on #E7F3EE): PASS stamps, corrected page, trust strip.

### Neutral

- **Paper** (#FBFBF7): every sheet, card and field.
- **Desk** (#E2E3E3): the page ground behind sheets.
- **Carbon** (#E8EDF2): header bands, evidence blocks, table heads, inset rows.
- **Rule** (#C9D2DA) and **Rule strong** (#8E9AA6): hairline row rules and box borders.
- **Ink secondary** (#41505F) and **Ink muted** (#51606E): supporting text and metadata.

### Named Rules

**The Two Stamps Rule.** Only red and green may carry a verdict. Ink, carbon and paper carry
everything else; a third accent is a different product.

**The Ruled, Not Rounded Rule.** Structure comes from 1–2px rules and square corners (2px radius);
cards, chips and inputs never soften into pills.

## Typography

**Display / Body / Label-Mono Fonts:** Archivo (fallback Plus Jakarta Sans, system-ui) for display
and headings; Inter for body copy; JetBrains Mono for every label, measurement, URL and code block.

### Hierarchy

- **Display** (Archivo 800, clamp 2.25–3.25rem, 0.98 line-height, uppercase on the landing):
  the inspection headline.
- **Headline / Section** (Archivo 700, 15–17px): finding titles and notes.
- **Body** (Inter 400, 15px, 1.6): prose, capped near 74 characters (30–32rem).
- **Body small** (Inter 400, 13px): evidence, corrections, in-panel copy.
- **Label** (JetBrains Mono 600, 11–12px, 0.10–0.12em tracking, uppercase): form labels, section
  headers, table heads, metadata, stamps.
- **Mono data** (JetBrains Mono 400–700, 12px, tabular): measured values, scores, prices, URLs.

## Layout

- **Sheet:** centered, max-width 72rem; the form's carbon band spans the sheet, then a two-column
  hero (copy left, sample table right) at 1024px and up.
- **Sections:** numbered, each a bordered block with a carbon header band; 16px gutters inside,
  16px between sections.
- **Tables:** ruled rows, 12px mono, header row on carbon; the measured column always precedes the
  result column.
- **Responsive:** the split panes collapse to tabs under 1024px; tables stay horizontal (no
  overflow at 390px); touch targets ≥44px.

## Elevation & Depth

Nearly flat. Sheets sit on the desk with one offset, soft shadow; everything inside a sheet is
separated by rules and carbon bands, never by elevation.

### Shadow Vocabulary

- `--shadow-sheet`: `0 1px 1px rgb(27 36 48 / 0.06), 0 18px 40px -24px rgb(27 36 48 / 0.45)` —
  the paper sheet on the desk.

## Shapes

- **Corners:** 2px on fields, buttons and chips; sheets and cards are square.
- **Rules:** 1px for rows, 2px ink for structural bands and section breaks.
- **Stamps:** outlined 2px, tracked caps, rotated −2°, used only for verdicts.
- **Checkboxes:** 14px outlined squares in tables and progress rows.
- **Icons:** authored 1.75px stroke SVGs; no emoji, no icon fonts.

## Components

- **Button** — ink-filled primary with paper text and mono caps; outlined secondary; ghost with a
  rule on hover; stamp-red danger. Built on `@ui-sdk/solid/button` (pending, focus retention).
- **Card** — a form section: paper, rule border, carbon header band, optional footer.
- **Badge** — square chip, 1px border, mono tracked caps; red for FAIL/critical, green for pass,
  carbon for neutral.
- **ScoreBar** — label + hint in mono caps, tabular value, square 2px meter in blue-black (≥50) or
  stamp red (<50); exposed as `role="meter"`.
- **Tabs** — mono caps, 2px ink underline with a stamp-red active rule, 44px targets, keyboard
  navigation from `@ui-sdk/solid/tabs`.
- **CopyBlock** — attached document: carbon header with a mono label and Copy action, ruled body in
  JetBrains Mono capped at 78 characters.
- **Alert** — 2px bordered notice with a stamped mono title.
- **Modal** — native `<dialog>` with a carbon header band and a Close control.

### Signature Component: Submitted vs. Corrected

Split pane from 1024px, tab toggle below. Both panes show the same real product image and price.

- **As submitted** — the live page with a `REJECTED` stamp, its title, price, description excerpt,
  and the failed checks ruled beneath it in stamp red.
- **As corrected** — the rewritten page with a `CORRECTED` stamp: benefit-led headline,
  subheadline, mono price, green trust strip with check icons, ink CTA, benefit bullets, two
  paragraphs, and buyer FAQs in an accordion.
- Images keep a fixed 160px height with `object-cover` and fall back to a carbon field with a
  labelled icon.

## Do's and Don'ts

### Do:

- **Do** put a verdict in a stamp and a measurement in mono; never describe what was not measured.
- **Do** number the report sections and keep the carbon header band on every one.
- **Do** rule rows with 1px and separate sections with 2px ink.
- **Do** keep labels and data at 11px or larger (mono caps for labels, tabular for numbers).
- **Do** show real states: queued, running, done, failed, empty, disabled, focus-visible.
- **Do** cap prose near 74 characters and keep touch targets at 44px.

### Don't:

- **Don't** introduce a third accent colour; red and green are verdicts, ink is structure.
- **Don't** round corners into pills, add glass, gradients, glow or decorative shadows.
- **Don't** put a card inside a card; use carbon bands and rules.
- **Don't** use emoji or unicode glyphs as icons; draw 1.75px SVGs.
- **Don't** inject raw LLM HTML; `innerHTML` is forbidden — render typed fields only.
- **Don't** use a tiny ALL-CAPS eyebrow above a heading; the form label has a job, an eyebrow does not.
