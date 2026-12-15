/**
 * ProductMend brand marks — authored SVG only (no icon libraries, no emoji).
 *
 * The mark is a stitched seam crossing a bold "M": the product mends broken
 * product pages, so the identity is a stitch, not a generic geometric glyph.
 * Ink strokes carry the letterform; a single emerald stitch is the one accent
 * (DESIGN.md — The One Accent Rule).
 */

export interface BrandMarkProps {
  class?: string;
  /** `inverse` for dark or emerald fills (favicon, footer on dark). */
  tone?: "ink" | "inverse";
}

export function BrandMark(props: BrandMarkProps) {
  const stroke = () => (props.tone === "inverse" ? "#FBFBF7" : "var(--color-ink)");
  // The stitch is the correction mark: stamp red on paper, paper on ink fills.
  const stitch = () => (props.tone === "inverse" ? "#FBFBF7" : "var(--color-stamp-red)");

  return (
    <svg
      viewBox="0 0 32 32"
      class={props.class ?? "h-7 w-7"}
      fill="none"
      aria-hidden="true"
    >
      {/* The M */}
      <path
        d="M6.5 25.5V8.5L16 18l9.5-9.5v17"
        stroke={stroke()}
        stroke-width="3"
        stroke-linecap="round"
        stroke-linejoin="round"
      />
      {/* The stitched seam */}
      <g stroke={stitch()} stroke-width="2" stroke-linecap="round">
        <path d="M3.6 24.4l3.4-3.4" />
        <path d="M9.4 18.6l3.4-3.4" />
        <path d="M15.2 12.8l3.4-3.4" />
      </g>
    </svg>
  );
}

export interface BrandProps {
  /** Hide the wordmark and show only the mark. */
  markOnly?: boolean;
  class?: string;
}

export function Brand(props: BrandProps) {
  return (
    <span class={["flex items-center gap-2.5", props.class ?? ""].join(" ")}>
      <BrandMark class="h-7 w-7 shrink-0" />
      {props.markOnly ? null : (
        <span class="text-[16px] font-extrabold tracking-[-0.03em] text-ink">
          ProductMend
        </span>
      )}
    </span>
  );
}
