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

<!-- impeccable:design-map -->
Name: ProductMend
Colors: primary: emerald #0E7C5B; secondary: crimson #C81E1E; tertiary: amber #B45309; neutral: canvas #FAFAF8; primary: emerald-deep #0A6247; primary: emerald-soft #ECFDF5 (+9 more in the sidecar)
Fonts: Plus Jakarta Sans (display, headline, body, body-sm, label); JetBrains Mono (mono)
Type sizes: display clamp(2.25rem, 4.5vw, 3.25rem), headline 1.0625rem, body 0.9375rem, body-sm 0.8125rem, label 0.6875rem, mono 0.75rem
Spacing: xs 4px, sm 8px, md 16px, lg 24px, xl 32px, 2xl 48px, 3xl 64px
Radius: button 6px, card 10px, pill 9999px
North Star: "The Merchant's Workbench"
Rules:
- The One Accent Rule. Emerald means "act" or "improved".
- The Tone-Not-Shadow Rule. Separate layers with the neutral ramp and hairline borders first;
Elevation:
- Panel — floating surfaces: dialogs, the skip link, elevated cards on scroll.
- Field — resting controls: inputs and buttons that sit on the surface.
Don't:
- Don't use purple/indigo/pink AI gradients, neon glow borders, or decorative glassmorphism.
- Don't build generic three-column feature grids with identical pastel icon boxes.
- Don't put a tiny ALL-CAPS eyebrow label above a heading.
- Don't nest a card inside a card, or a one-sided accent bar down a rounded box.
- Don't use emoji or unicode glyphs as UI icons; draw a 1.75px SVG in the same family.
- Don't inject raw LLM HTML into the DOM; `innerHTML` is forbidden — render typed fields only.
- Don't use monospace as a "technical" costume for prose, or gradients as text fills.
Do:
- Do reserve emerald for actions and improvement; use the neutral ramp for everything else.
- Do use JetBrains Mono with tabular numerals for scores, prices, URLs, evidence and JSON-LD.
- Do separate surfaces with hairlines and the muted field before reaching for a shadow.
- Do compose screens from the eight primitives; add a new primitive only when two pages need it.
- Do cap prose at ~74 characters (30rem for 15px, 26rem for 13px) and keep labels at 11px or
- Do show real states: loading, empty, error, disabled, focus-visible (2px emerald ring).
- Do respect `prefers-reduced-motion`; the only authored motion is a 260ms rise-in on results.
Components (13): Button, Card, Badge, ScoreBar, Tabs, CopyBlock, Modal, Alert, Primary Button, Secondary Button, URL Input, Score Bar, Copy Block
Map: frontend/src/components/ui/
Full: .impeccable/design-full.md (read a section when you need its detail)
