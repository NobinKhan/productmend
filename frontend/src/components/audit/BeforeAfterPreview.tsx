import type { JSX } from "@solidjs/web";
import { createSignal, For, Show } from "solid-js";
import {
  Accordion,
  AccordionHeader,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
} from "@ui-sdk/solid/accordion";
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
      <div class="mb-3 flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
        <h2 id="preview-heading" class="text-[17px] font-bold tracking-[-0.02em]">
          Before vs. After
        </h2>
        <p class="text-[12px] text-ink-muted">Same product, same price — rewritten to convert.</p>
      </div>

      {/* Mobile: tab toggle */}
      <div class="mt-3 lg:hidden">
        <Tabs
          label="Product preview version"
          items={[
            { value: "before", label: "Before", content: before() },
            { value: "after", label: "After", content: after() },
          ]}
        />
      </div>

      {/* Desktop: split pane */}
      <div class="mt-3 hidden gap-4 lg:grid lg:grid-cols-2 lg:items-start">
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
          <h3 class="text-[12px] font-bold uppercase tracking-[0.08em] text-ink-secondary">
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

function CheckIcon(props: { class?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      class={props.class ?? "h-3.5 w-3.5"}
      fill="none"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="m5 13 4 4L19 7" />
    </svg>
  );
}

function AlertIcon(props: { class?: string }) {
  return (
    <svg
      viewBox="0 0 24 24"
      class={props.class ?? "h-3.5 w-3.5"}
      fill="none"
      stroke="currentColor"
      stroke-width="1.75"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d="M12 9v4m0 3.5h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
    </svg>
  );
}

function ProductImage(props: { url: string | null; alt: string }) {
  const [failed, setFailed] = createSignal(false);
  const showImage = () => Boolean(props.url) && !failed();

  return (
    <Show
      when={showImage()}
      fallback={
        <div class="flex h-44 w-full flex-col items-center justify-center gap-1.5 rounded-[6px] bg-subtle text-ink-muted">
          <svg
            viewBox="0 0 24 24"
            class="h-5 w-5"
            fill="none"
            stroke="currentColor"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            aria-hidden="true"
          >
            <rect x="3" y="5" width="18" height="14" rx="2" />
            <path d="m3 15 5-5 4 4 3-3 6 6" />
          </svg>
          <span class="text-[12px]">
            {props.url ? "Product image could not be loaded" : "No product image detected"}
          </span>
        </div>
      }
    >
      <img
        src={props.url ?? ""}
        alt={props.alt}
        class="h-44 w-full rounded-[6px] bg-subtle object-cover"
        loading="lazy"
        decoding="async"
        onError={() => setFailed(true)}
      />
    </Show>
  );
}

function PriceLine(props: { price: string | null; currency: string | null; large?: boolean }) {
  return (
    <Show when={props.price}>
      <p class="flex items-baseline gap-1.5">
        <span
          class={[
            "tabular font-mono font-semibold text-ink",
            props.large ? "text-xl" : "text-lg",
          ].join(" ")}
        >
          {props.currency === "USD" ? "$" : ""}
          {props.price}
        </span>
        <Show when={props.currency && props.currency !== "USD"}>
          <span class="text-[11px] font-medium uppercase tracking-[0.06em] text-ink-muted">
            {props.currency}
          </span>
        </Show>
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
      <p class="mt-2 line-clamp-4 max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
        {props.extracted.description_text || "No product description detected."}
      </p>
      <ul class="mt-3 space-y-1.5 border-t border-hairline pt-3">
        <For each={props.leaks.slice(0, 4)}>
          {(leak) => (
            <li class="flex items-start gap-2 text-[12px] leading-snug text-danger">
              <AlertIcon class="mt-px h-3.5 w-3.5 shrink-0" />
              <span>{leak.title}</span>
            </li>
          )}
        </For>
      </ul>
    </article>
  );
}

function AfterPane(props: { extracted: ExtractedPage; rewritten: RewritePayload }) {
  const faqValues = () => props.rewritten.faqs.map((_, index) => String(index));

  return (
    <article aria-label="Rewritten product page">
      <ProductImage url={props.extracted.primary_image_url} alt={props.rewritten.headline} />
      <div class="mt-3 space-y-1.5">
        <h4 class="text-[17px] font-bold leading-snug tracking-[-0.015em] text-ink">
          {props.rewritten.headline}
        </h4>
        <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
          {props.rewritten.subheadline}
        </p>
        <PriceLine price={props.extracted.price} currency={props.extracted.currency} large />
      </div>

      <ul class="mt-3 space-y-1 bg-accent-soft px-3 py-2.5">
        <For each={props.rewritten.trust_strip}>
          {(item) => (
            <li class="flex items-start gap-2 text-[12px] font-medium leading-snug text-accent">
              <CheckIcon class="mt-px h-3.5 w-3.5 shrink-0" />
              <span>{item}</span>
            </li>
          )}
        </For>
      </ul>

      <button
        type="button"
        class="mt-3 h-11 w-full rounded-[6px] bg-accent text-[14px] font-semibold text-white shadow-[var(--shadow-field)] hover:bg-accent-hover active:translate-y-px"
      >
        {props.rewritten.cta_label}
      </button>

      <ul class="mt-4 space-y-2">
        <For each={props.rewritten.benefit_bullets}>
          {(bullet) => (
            <li class="flex items-start gap-2 text-[13px] leading-snug text-ink">
              <CheckIcon class="mt-0.5 h-4 w-4 shrink-0 text-accent" />
              <span class="max-w-[26rem]">{bullet}</span>
            </li>
          )}
        </For>
      </ul>

      <div class="mt-4 space-y-2 border-t border-hairline pt-3">
        <For each={props.rewritten.description_paragraphs}>
          {(paragraph) => (
            <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">{paragraph}</p>
          )}
        </For>
      </div>

      <Show when={props.rewritten.faqs.length > 0}>
        <Accordion defaultValue={faqValues().slice(0, 1)} class="mt-4 border-t border-hairline">
          <For each={props.rewritten.faqs}>
            {(faq, index) => (
              <AccordionItem value={String(index())} class="border-b border-hairline">
                <AccordionHeader>
                  <AccordionTrigger
                    class="flex w-full items-center justify-between gap-3 py-2.5 text-left text-[13px] font-semibold text-ink hover:text-accent"
                  >
                    {faq.question}
                    <svg
                      viewBox="0 0 24 24"
                      class="h-4 w-4 shrink-0 text-ink-muted"
                      fill="none"
                      stroke="currentColor"
                      stroke-width="1.75"
                      stroke-linecap="round"
                      stroke-linejoin="round"
                      aria-hidden="true"
                    >
                      <path d="m6 9 6 6 6-6" />
                    </svg>
                  </AccordionTrigger>
                </AccordionHeader>
                <AccordionPanel class="pb-3">
                  <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
                    {faq.answer}
                  </p>
                </AccordionPanel>
              </AccordionItem>
            )}
          </For>
        </Accordion>
      </Show>
    </article>
  );
}
