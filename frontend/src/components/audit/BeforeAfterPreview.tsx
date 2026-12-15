import type { JSX } from "@solidjs/web";
import { For, Show } from "solid-js";
import type { ExtractedPage, RevenueLeak, RewritePayload } from "../../types/api";
import { Badge } from "../ui/Badge";
import { Card } from "../ui/Card";
import { Tabs } from "../ui/Tabs";

export interface BeforeAfterPreviewProps {
  extracted: ExtractedPage;
  rewritten: RewritePayload;
  leaks: RevenueLeak[];
}

/**
 * The signature Before vs. After product preview (DESIGN.md §5).
 * Split-pane on desktop, tab toggle on mobile. Rendered purely from typed
 * JSON fields — no raw LLM HTML is ever injected.
 */
export function BeforeAfterPreview(props: BeforeAfterPreviewProps) {
  const before = () => <BeforePane extracted={props.extracted} leaks={props.leaks} />;
  const after = () => <AfterPane extracted={props.extracted} rewritten={props.rewritten} />;

  return (
    <section aria-labelledby="preview-heading">
      <div class="mb-3 flex items-center justify-between gap-3">
        <h2 id="preview-heading" class="text-base font-bold tracking-[-0.01em]">
          Before vs. After
        </h2>
        <p class="text-[12px] text-ink-muted">Same product, same price — rewritten to convert.</p>
      </div>

      {/* Mobile: tab toggle */}
      <div class="lg:hidden">
        <Tabs
          label="Product preview version"
          items={[
            { value: "before", label: "Before", content: before() },
            { value: "after", label: "After", content: after() },
          ]}
        />
      </div>

      {/* Desktop: split pane */}
      <div class="hidden gap-4 lg:grid lg:grid-cols-2">
        <PaneShell title="Before" tone="danger">
          {before()}
        </PaneShell>
        <PaneShell title="After" tone="success">
          {after()}
        </PaneShell>
      </div>
    </section>
  );
}

function PaneShell(props: { title: string; tone: "danger" | "success"; children: JSX.Element }) {
  return (
    <Card
      padded={false}
      header={
        <div class="flex items-center justify-between">
          <h3 class="text-[13px] font-bold uppercase tracking-[0.06em] text-ink-secondary">
            {props.title}
          </h3>
          <Badge tone={props.tone}>{props.tone === "success" ? "Optimized" : "Live page"}</Badge>
        </div>
      }
    >
      <div class="p-4">{props.children}</div>
    </Card>
  );
}

function ProductImage(props: { url: string | null; alt: string }) {
  return (
    <Show
      when={props.url}
      fallback={
        <div class="flex h-44 w-full items-center justify-center rounded-[6px] border border-dashed border-strong bg-subtle text-[12px] text-ink-muted">
          No product image detected
        </div>
      }
    >
      {(url) => (
        <img
          src={url()}
          alt={props.alt}
          class="h-44 w-full rounded-[6px] border border-hairline object-cover"
          loading="lazy"
        />
      )}
    </Show>
  );
}

function PriceLine(props: { price: string | null; currency: string | null }) {
  return (
    <Show when={props.price}>
      <p class="tabular font-mono text-lg font-semibold text-ink">
        {props.currency === "USD" ? "$" : ""}
        {props.price}
        {props.currency && props.currency !== "USD" ? ` ${props.currency}` : ""}
      </p>
    </Show>
  );
}

function BeforePane(props: { extracted: ExtractedPage; leaks: RevenueLeak[] }) {
  return (
    <article aria-label="Original product page">
      <ProductImage url={props.extracted.primary_image_url} alt={props.extracted.title ?? "Product"} />
      <div class="mt-3 space-y-1">
        <h4 class="text-[15px] font-semibold leading-snug text-ink">
          {props.extracted.title ?? props.extracted.h1s[0] ?? "Untitled product"}
        </h4>
        <PriceLine price={props.extracted.price} currency={props.extracted.currency} />
      </div>
      <p class="mt-2 line-clamp-4 text-[13px] leading-relaxed text-ink-secondary">
        {props.extracted.description_text || "No product description detected."}
      </p>
      <ul class="mt-3 space-y-1.5">
        <For each={props.leaks.slice(0, 4)}>
          {(leak) => (
            <li class="flex items-start gap-2 text-[12px] leading-snug text-danger">
              <span aria-hidden="true" class="mt-[3px] inline-block h-1.5 w-1.5 shrink-0 rounded-full bg-danger" />
              <span>{leak.title}</span>
            </li>
          )}
        </For>
      </ul>
    </article>
  );
}

function AfterPane(props: { extracted: ExtractedPage; rewritten: RewritePayload }) {
  return (
    <article aria-label="Rewritten product page">
      <ProductImage url={props.extracted.primary_image_url} alt={props.rewritten.headline} />
      <div class="mt-3 space-y-1">
        <h4 class="text-[17px] font-bold leading-snug tracking-[-0.01em] text-ink">
          {props.rewritten.headline}
        </h4>
        <p class="text-[13px] leading-relaxed text-ink-secondary">{props.rewritten.subheadline}</p>
        <PriceLine price={props.extracted.price} currency={props.extracted.currency} />
      </div>

      <ul class="mt-3 bg-accent-soft px-3 py-2">
        <For each={props.rewritten.trust_strip}>
          {(item) => (
            <li class="flex items-center gap-2 py-0.5 text-[12px] font-medium text-accent">
              <svg viewBox="0 0 24 24" class="h-3.5 w-3.5 shrink-0" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                <path d="m5 13 4 4L19 7" />
              </svg>
              <span>{item}</span>
            </li>
          )}
        </For>
      </ul>

      <button
        type="button"
        class="mt-3 h-11 w-full rounded-[6px] bg-accent text-[14px] font-semibold text-white hover:bg-accent-hover"
      >
        {props.rewritten.cta_label}
      </button>

      <ul class="mt-3 space-y-1.5">
        <For each={props.rewritten.benefit_bullets}>
          {(bullet) => (
            <li class="flex items-start gap-2 text-[13px] leading-snug text-ink">
              <span aria-hidden="true" class="mt-[6px] inline-block h-1.5 w-1.5 shrink-0 rounded-full bg-accent" />
              <span>{bullet}</span>
            </li>
          )}
        </For>
      </ul>

      <div class="mt-3 space-y-2">
        <For each={props.rewritten.description_paragraphs}>
          {(paragraph) => (
            <p class="text-[13px] leading-relaxed text-ink-secondary">{paragraph}</p>
          )}
        </For>
      </div>

      <div class="mt-3 divide-y divide-hairline border-t border-hairline">
        <For each={props.rewritten.faqs}>
          {(faq) => (
            <details class="py-2">
              <summary class="cursor-pointer text-[13px] font-semibold text-ink">{faq.question}</summary>
              <p class="mt-1 max-w-[28rem] text-[13px] leading-relaxed text-ink-secondary">{faq.answer}</p>
            </details>
          )}
        </For>
      </div>
    </article>
  );
}
