/**
 * A compact, clearly-labelled sample audit for the landing hero.
 *
 * It shows the product's actual mechanism — a measured leak turning into a
 * shipped fix — instead of a decorative illustration. All numbers are marked
 * as a sample so nothing reads as a real customer claim (PRODUCT.md evidence
 * rule).
 */

export function HeroSample() {
  return (
    <figure
      class="rise-in rounded-[10px] border border-hairline bg-surface p-4 shadow-[var(--shadow-panel)] sm:p-5"
      aria-label="Sample audit of a desk lamp product page"
    >
      <figcaption class="flex items-center justify-between gap-3">
        <span class="text-[12px] font-semibold text-ink-secondary">Aurora Desk Lamp</span>
        <span class="rounded-full border border-hairline bg-subtle px-2 py-0.5 text-[11px] font-semibold uppercase tracking-[0.06em] text-ink-muted">
          Sample audit
        </span>
      </figcaption>

      <div class="mt-3 flex items-center gap-3 border-b border-hairline pb-3">
        <div class="flex items-baseline gap-1.5">
          <span class="tabular font-mono text-lg font-semibold text-danger line-through decoration-danger/40">
            38
          </span>
          <svg
            viewBox="0 0 24 24"
            class="h-4 w-4 text-ink-muted"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M5 12h14m-6-6 6 6-6 6" />
          </svg>
          <span class="tabular font-mono text-xl font-semibold text-accent">81</span>
        </div>
        <span class="text-[11px] font-semibold uppercase tracking-[0.06em] text-ink-muted">
          CRO score
        </span>
      </div>

      <div class="mt-3 space-y-2">
        <div class="flex items-start gap-2 bg-danger-soft px-3 py-2">
          <svg
            viewBox="0 0 24 24"
            class="mt-0.5 h-3.5 w-3.5 shrink-0 text-danger"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M12 9v4m0 3.5h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
          </svg>
          <p class="text-[12px] leading-snug text-danger">
            Supplier copy — “The base is metal. The arm is adjustable.”
          </p>
        </div>

        <div class="flex items-start gap-2 bg-accent-soft px-3 py-2">
          <svg
            viewBox="0 0 24 24"
            class="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="m5 13 4 4L19 7" />
          </svg>
          <p class="text-[12px] leading-snug text-accent">
            Benefit-led headline, trust strip and answer-ready FAQs — shipped.
          </p>
        </div>
      </div>

      <div class="mt-3 flex flex-wrap items-center justify-between gap-2 border-t border-hairline pt-3">
        <span class="font-mono text-[12px] text-ink-muted">schema.org/Product · FAQPage</span>
        <span class="inline-flex items-center gap-1 text-[12px] font-semibold text-accent">
          <svg
            viewBox="0 0 24 24"
            class="h-3.5 w-3.5"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <path d="M12 3v12m0 0 4-4m-4 4-4-4M4 21h16" />
          </svg>
          JSON-LD ready to paste
        </span>
      </div>
    </figure>
  );
}
