/**
 * The hero's sample inspection table — the product's mechanism drawn as a
 * quality-control sheet: measured rows, a stamped verdict, and the fix
 * column. Clearly labelled as a sample; no customer claims.
 */

interface SampleRow {
  check: string;
  measured: string;
  pass: boolean;
}

const ROWS: SampleRow[] = [
  { check: "Product schema", measured: "no image · brand · sku", pass: false },
  { check: "Offer availability", measured: "missing", pass: false },
  { check: "Description benefits", measured: "312 words · specs only", pass: false },
  { check: "Trust microcopy", measured: "shipping · returns · warranty", pass: false },
  { check: "FAQ / FAQPage schema", measured: "none present", pass: false },
  { check: "Primary CTA", measured: '"Add to Cart"', pass: true },
  { check: "Viewport meta", measured: "present", pass: true },
];

export function InspectionPreview() {
  return (
    <figure
      class="stamp-in border-y-2 border-ink bg-paper"
      aria-label="Sample inspection of a product page"
    >
      <div class="flex items-center justify-between gap-3 border-b-2 border-ink bg-carbon px-3 py-2">
        <span class="font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
          Form QC-100 · Sample
        </span>
        <span class="font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
          Aurora Desk Lamp
        </span>
      </div>

      <div class="flex items-start justify-between gap-4 px-3 pt-3">
        <div>
          <p class="font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-muted">
            Verdict
          </p>
          <p class="mt-1 flex items-baseline gap-1">
            <span class="tabular font-mono text-[40px] font-bold leading-none text-stamp-red">41</span>
            <span class="font-mono text-[12px] text-ink-muted">/100</span>
          </p>
        </div>
        <span class="stamp text-stamp-red">Fail</span>
      </div>

      <table class="mt-3 w-full border-collapse font-mono text-[12px]">
        <thead>
          <tr class="border-y border-rule-strong bg-carbon/60">
            <th class="px-3 py-1 text-left text-[11px] uppercase tracking-[0.12em] text-ink-muted">Check</th>
            <th class="px-2 py-1 text-left text-[11px] uppercase tracking-[0.12em] text-ink-muted">Measured</th>
            <th class="px-3 py-1 text-right text-[11px] uppercase tracking-[0.12em] text-ink-muted">Result</th>
          </tr>
        </thead>
        <tbody>
          {ROWS.map((row) => (
            <tr class="rule-row">
              <td class="px-3 py-1.5">
                <span class="mr-1.5 inline-block h-2.5 w-2.5 border border-ink align-[-1px]" />
                {row.check}
              </td>
              <td class="px-2 py-1.5 text-ink-secondary">{row.measured}</td>
              <td class={["px-3 py-1.5 text-right font-bold", row.pass ? "text-pass" : "text-stamp-red"].join(" ")}>
                {row.pass ? "✓ PASS" : "✕ FAIL"}
              </td>
            </tr>
          ))}
        </tbody>
      </table>

      <div class="flex items-center justify-between gap-3 border-t-2 border-ink px-3 py-2">
        <span class="font-mono text-[12px] text-ink-muted">schema.org/Product · FAQPage</span>
        <span class="stamp text-pass">Fix queued</span>
      </div>
    </figure>
  );
}
