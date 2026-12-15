import { createEffect, createSignal, For, Show } from "solid-js";
import {
  Accordion,
  AccordionHeader,
  AccordionItem,
  AccordionPanel,
  AccordionTrigger,
} from "@ui-sdk/solid/accordion";
import type { ExtractedPage, RevenueLeak, RewritePayload } from "../../types/api";
import { Tabs } from "../ui/Tabs";

export interface BeforeAfterPreviewProps {
  extracted: ExtractedPage;
  rewritten: RewritePayload;
  leaks: RevenueLeak[];
}

/**
 * The signature Before vs. After, drawn as the submitted page and the
 * corrected page of an inspection. Split pane from 1024px, tab toggle below.
 */
export function BeforeAfterPreview(props: BeforeAfterPreviewProps) {
  const before = () => <BeforePane extracted={props.extracted} leaks={props.leaks} />;
  const after = () => <AfterPane extracted={props.extracted} rewritten={props.rewritten} />;

  return (
    <section aria-labelledby="preview-heading" class="border border-rule-strong bg-paper">
      <header class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-ink bg-carbon px-4 py-2.5">
        <h2 id="preview-heading" class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink">
          Section 3 · Page as submitted vs. corrected
        </h2>
        <span class="font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
          Same product · same price
        </span>
      </header>

      <div class="p-4 lg:hidden">
        <Tabs
          label="Page version"
          items={[
            { value: "before", label: "As submitted", content: before() },
            { value: "after", label: "As corrected", content: after() },
          ]}
        />
      </div>

      <div class="hidden gap-0 lg:grid lg:grid-cols-2 lg:items-start">
        <div class="border-r border-rule-strong p-4">
          <PaneHeader label="As submitted" tone="fail" />
          {before()}
        </div>
        <div class="p-4">
          <PaneHeader label="As corrected" tone="pass" />
          {after()}
        </div>
      </div>
    </section>
  );
}

function PaneHeader(props: { label: string; tone: "fail" | "pass" }) {
  return (
    <div class="mb-3 flex items-center justify-between gap-3">
      <h3 class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
        {props.label}
      </h3>
      <span class={["stamp", props.tone === "pass" ? "text-pass" : "text-stamp-red"].join(" ")}>
        {props.tone === "pass" ? "Corrected" : "Rejected"}
      </span>
    </div>
  );
}

function CheckIcon(props: { class?: string }) {
  return (
    <svg viewBox="0 0 24 24" class={props.class ?? "h-3.5 w-3.5"} fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="m5 13 4 4L19 7" />
    </svg>
  );
}

function AlertIcon(props: { class?: string }) {
  return (
    <svg viewBox="0 0 24 24" class={props.class ?? "h-3.5 w-3.5"} fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="M12 9v4m0 3.5h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" />
    </svg>
  );
}

function ProductImage(props: { url: string | null; alt: string }) {
  const original = () => props.url ?? "";
  // Many stores publish http:// og:image URLs; upgrade to https for
  // mixed-content safety, falling back to the original on error.
  const upgraded = () =>
    original().startsWith("http://") ? `https://${original().slice(7)}` : original();

  const [src, setSrc] = createSignal(upgraded());
  const [failed, setFailed] = createSignal(false);

  createEffect(
    () => props.url,
    () => {
      setFailed(false);
      setSrc(upgraded());
    },
  );

  const showImage = () => Boolean(props.url) && !failed();

  const onError = () => {
    if (src() !== original()) {
      setSrc(original());
    } else {
      setFailed(true);
    }
  };

  return (
    <Show
      when={showImage()}
      fallback={
        <div class="flex h-40 w-full flex-col items-center justify-center gap-1.5 border border-rule bg-carbon text-ink-muted">
          <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <rect x="3" y="5" width="18" height="14" rx="2" />
            <path d="m3 15 5-5 4 4 3-3 6 6" />
          </svg>
          <span class="font-mono text-[12px]">
            {props.url ? "Image could not be loaded" : "No product image detected"}
          </span>
        </div>
      }
    >
      <img
        src={src()}
        alt={props.alt}
        class="h-40 w-full border border-rule bg-carbon object-cover"
        loading="lazy"
        decoding="async"
        onError={onError}
      />
    </Show>
  );
}

function PriceLine(props: { price: string | null; currency: string | null; large?: boolean }) {
  return (
    <Show when={props.price}>
      <p class="flex items-baseline gap-1.5">
        <span class={["tabular font-mono font-bold text-ink", props.large ? "text-xl" : "text-lg"].join(" ")}>
          {props.currency === "USD" ? "$" : ""}
          {props.price}
        </span>
        <Show when={props.currency && props.currency !== "USD"}>
          <span class="font-mono text-[12px] font-bold uppercase tracking-[0.1em] text-ink-muted">
            {props.currency}
          </span>
        </Show>
      </p>
    </Show>
  );
}

function BeforePane(props: { extracted: ExtractedPage; leaks: RevenueLeak[] }) {
  return (
    <article aria-label="Page as submitted">
      <ProductImage url={props.extracted.primary_image_url} alt={props.extracted.title ?? "Product"} />
      <div class="mt-3 space-y-1">
        <h4 class="font-display text-[15px] font-bold leading-snug text-ink">
          {props.extracted.title ?? props.extracted.h1s[0] ?? "Untitled product"}
        </h4>
        <PriceLine price={props.extracted.price} currency={props.extracted.currency} />
      </div>
      <p class="mt-2 line-clamp-4 max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
        {props.extracted.description_text || "No product description detected."}
      </p>
      <ul class="mt-3 border-t border-rule pt-2">
        <For each={props.leaks.slice(0, 4)}>
          {(leak) => (
            <li class="rule-row flex items-start gap-2 py-1.5 text-[12px] leading-snug text-stamp-red last:border-b-0">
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
    <article aria-label="Page as corrected">
      <ProductImage url={props.extracted.primary_image_url} alt={props.rewritten.headline} />
      <div class="mt-3 space-y-1.5">
        <h4 class="font-display text-[17px] font-bold leading-snug tracking-[-0.01em] text-ink">
          {props.rewritten.headline}
        </h4>
        <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
          {props.rewritten.subheadline}
        </p>
        <PriceLine price={props.extracted.price} currency={props.extracted.currency} large />
      </div>

      <ul class="mt-3 space-y-1 border border-rule bg-pass-soft px-2.5 py-2">
        <For each={props.rewritten.trust_strip}>
          {(item) => (
            <li class="flex items-start gap-2 font-mono text-[12px] leading-snug text-pass">
              <CheckIcon class="mt-px h-3.5 w-3.5 shrink-0" />
              <span>{item}</span>
            </li>
          )}
        </For>
      </ul>

      <button
        type="button"
        class="mt-3 h-10 w-full border border-ink bg-ink font-mono text-[12px] font-bold uppercase tracking-[0.1em] text-paper hover:bg-blue-black active:translate-y-px"
      >
        {props.rewritten.cta_label}
      </button>

      <ul class="mt-4 space-y-2">
        <For each={props.rewritten.benefit_bullets}>
          {(bullet) => (
            <li class="flex items-start gap-2 text-[13px] leading-snug text-ink">
              <CheckIcon class="mt-0.5 h-4 w-4 shrink-0 text-pass" />
              <span class="max-w-[26rem]">{bullet}</span>
            </li>
          )}
        </For>
      </ul>

      <div class="mt-4 space-y-2 border-t border-rule pt-3">
        <For each={props.rewritten.description_paragraphs}>
          {(paragraph) => (
            <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">{paragraph}</p>
          )}
        </For>
      </div>

      <Show when={props.rewritten.faqs.length > 0}>
        <Accordion defaultValue={faqValues().slice(0, 1)} class="mt-4 border-t border-rule">
          <For each={props.rewritten.faqs}>
            {(faq, index) => (
              <AccordionItem value={String(index())} class="border-b border-rule">
                <AccordionHeader>
                  <AccordionTrigger class="flex w-full items-center justify-between gap-3 py-2.5 text-left font-mono text-[12px] font-bold uppercase tracking-[0.06em] text-ink hover:text-blue-black">
                    {faq.question}
                    <svg viewBox="0 0 24 24" class="h-4 w-4 shrink-0 text-ink-muted" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                      <path d="m6 9 6 6 6-6" />
                    </svg>
                  </AccordionTrigger>
                </AccordionHeader>
                <AccordionPanel class="pb-3">
                  <p class="max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">{faq.answer}</p>
                </AccordionPanel>
              </AccordionItem>
            )}
          </For>
        </Accordion>
      </Show>
    </article>
  );
}
