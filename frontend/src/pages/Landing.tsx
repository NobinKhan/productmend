import { createMemo, createSignal, For, Show } from "solid-js";
import { InspectionPreview } from "../components/InspectionPreview";
import { Turnstile } from "../components/Turnstile";
import { Alert } from "../components/ui/Alert";
import { Button } from "../components/ui/Button";
import { ApiError, runFreeAudit } from "../lib/api";
import type { AuditResponse, AuditStep, AuditStepEvent } from "../types/api";
import { ReportView } from "./ReportView";

type StepStatus = "pending" | "active" | "done";

interface StepState extends AuditStepEvent {
  status: StepStatus;
}

const STEP_ORDER: { step: AuditStep; message: string }[] = [
  { step: "fetching_page", message: "Fetching the product page" },
  { step: "checking_seo_geo", message: "Checking SEO & AI-search signals" },
  { step: "finding_conversion_leaks", message: "Finding conversion leaks" },
  { step: "rewriting_product_page", message: "Rewriting the product page" },
];

const FACTS = [
  { value: "10 s", label: "from URL to a corrected page" },
  { value: "4", label: "measured scores: CRO, SEO, GEO, overall" },
  { value: "3", label: "attachments: copy, HTML, JSON-LD" },
];

export function Landing() {
  const [url, setUrl] = createSignal("");
  const [pastedHtml, setPastedHtml] = createSignal("");
  const [showPaste, setShowPaste] = createSignal(false);
  const [turnstileToken, setTurnstileToken] = createSignal("");
  const [turnstileUnavailable, setTurnstileUnavailable] = createSignal(false);
  const [running, setRunning] = createSignal(false);
  const [steps, setSteps] = createSignal<StepState[]>([]);
  const [error, setError] = createSignal<string | null>(null);
  const [result, setResult] = createSignal<AuditResponse | null>(null);

  const canSubmit = createMemo(() => !running() && url().trim().length > 0);
  const completed = createMemo(() => steps().filter((entry) => entry.status === "done").length);

  const submit = async (event: SubmitEvent) => {
    event.preventDefault();
    if (!canSubmit()) return;

    setRunning(true);
    setError(null);
    setResult(null);
    setSteps(STEP_ORDER.map((entry) => ({ ...entry, status: "pending" as StepStatus })));

    const html = showPaste() && pastedHtml().trim().length > 200 ? pastedHtml() : undefined;

    try {
      const report = await runFreeAudit(
        { url: url().trim(), html, turnstile_token: turnstileToken() },
        {
          onStep: (event: AuditStepEvent) => {
            setSteps((previous) =>
              previous.map((entry) => {
                if (entry.step === event.step) {
                  return { ...entry, message: event.message, status: "active" };
                }
                const activeIndex = STEP_ORDER.findIndex((s) => s.step === event.step);
                const entryIndex = STEP_ORDER.findIndex((s) => s.step === entry.step);
                return entryIndex < activeIndex ? { ...entry, status: "done" } : entry;
              }),
            );
          },
        },
      );
      setSteps((previous) => previous.map((entry) => ({ ...entry, status: "done" })));
      setResult(report);
    } catch (caught) {
      if (caught instanceof ApiError) {
        setError(caught.message);
      } else {
        setError("Something went wrong while inspecting this page. Please try again.");
      }
    } finally {
      setRunning(false);
    }
  };

  return (
    <div class="space-y-8">
      <section class="sheet" aria-labelledby="hero-heading">
        <div class="carbon-band flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 px-4 py-2.5 sm:px-6">
          <span class="font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
            Form PM-100 · Product page inspection
          </span>
          <span class="font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
            Rev 1 · Web
          </span>
        </div>

        <div class="grid gap-8 px-4 py-6 sm:px-6 sm:py-8 lg:grid-cols-[1.05fr_0.95fr] lg:items-start">
          <div>
            <h1
              id="hero-heading"
              class="max-w-[20ch] font-display text-[clamp(2.25rem,4.5vw,3.25rem)] font-extrabold uppercase leading-[0.98] tracking-[-0.02em] text-ink"
            >
              Find what costs you sales.
            </h1>
            <p class="mt-4 max-w-[30rem] text-[15px] leading-relaxed text-ink-secondary">
              Paste a live product URL. ProductMend inspects the page against measured checks, stamps
              a verdict, and hands back a corrected page with the schema kit attached.
            </p>

            <dl class="mt-6 border-t border-rule-strong">
              <For each={FACTS}>
                {(fact) => (
                  <div class="rule-row flex items-baseline gap-4 py-2">
                    <dt class="w-14 shrink-0 tabular font-mono text-lg font-bold text-ink">
                      {fact.value}
                    </dt>
                    <dd class="font-mono text-[11px] uppercase tracking-[0.08em] text-ink-muted">
                      {fact.label}
                    </dd>
                  </div>
                )}
              </For>
            </dl>
          </div>

          <InspectionPreview />
        </div>

        <form onSubmit={(event) => void submit(event)} class="border-t-2 border-ink px-4 py-5 sm:px-6">
          <label for="product-url" class="form-label">
            Product page URL
          </label>
          <div class="mt-1.5 flex flex-col gap-2 sm:flex-row">
            <input
              id="product-url"
              type="url"
              required
              inputmode="url"
              autocomplete="url"
              placeholder="https://yourstore.com/products/example"
              value={url()}
              onInput={(event) => setUrl(event.currentTarget.value)}
              class="h-11 w-full border border-ink bg-paper px-3 font-mono text-[13px] text-ink placeholder:text-ink-muted focus:border-blue-black focus:outline-none sm:min-w-0 sm:flex-1"
            />
            <Button type="submit" size="lg" loading={running()} disabled={!canSubmit()}>
              {running() ? "Inspecting…" : "Run inspection"}
            </Button>
          </div>
          <p class="mt-1.5 font-mono text-[11px] uppercase tracking-[0.08em] text-ink-muted">
            Two free inspections per hour · no sign-up required
          </p>

          <div class="mt-4">
            <button
              type="button"
              class="font-mono text-[11px] font-bold uppercase tracking-[0.08em] text-blue-black underline-offset-2 hover:underline"
              aria-expanded={showPaste() ? "true" : "false"}
              aria-controls="paste-html-panel"
              onClick={() => setShowPaste((open) => !open)}
            >
              {showPaste() ? "Hide HTML attachment" : "Store blocking scrapers? Attach the page HTML"}
            </button>
            <Show when={showPaste()}>
              <div id="paste-html-panel" class="mt-2">
                <label for="pasted-html" class="form-label">
                  Page HTML (view-source → copy all)
                </label>
                <textarea
                  id="pasted-html"
                  rows="6"
                  value={pastedHtml()}
                  onInput={(event) => setPastedHtml(event.currentTarget.value)}
                  class="mt-1 w-full border border-ink bg-paper px-3 py-2 font-mono text-[12px] text-ink placeholder:text-ink-muted focus:border-blue-black focus:outline-none"
                  placeholder="<!doctype html> …"
                />
              </div>
            </Show>
          </div>

          <div class="mt-4">
            <Turnstile
              onToken={(token) => setTurnstileToken(token)}
              onUnavailable={() => setTurnstileUnavailable(true)}
            />
            <Show when={turnstileUnavailable()}>
              <p class="font-mono text-[11px] text-ink-muted">
                Bot verification unavailable — development mode still runs the inspection.
              </p>
            </Show>
          </div>
        </form>

        <Show when={error()}>
          {(message) => (
            <div class="px-4 pb-5 sm:px-6">
              <Alert tone="error" title="Inspection failed">
                {message()}
              </Alert>
            </div>
          )}
        </Show>

        <Show when={steps().length > 0}>
          <div class="border-t border-rule-strong px-4 py-4 sm:px-6">
            <div class="flex items-baseline justify-between gap-3">
              <p class="font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-ink">
                {running() ? "Inspection in progress" : error() ? "Stopped before completion" : "Inspection complete"}
              </p>
              <span class="tabular font-mono text-[11px] text-ink-muted">
                {completed()}/{steps().length}
              </span>
            </div>
            <ol class="mt-2 border border-rule-strong" aria-live="polite" aria-label="Inspection progress">
              <For each={steps()}>
                {(entry) => (
                  <li class="rule-row flex items-center justify-between gap-3 px-3 py-1.5 font-mono text-[11px] last:border-b-0">
                    <span class="flex min-w-0 items-center gap-2">
                      <span class="check-box shrink-0 text-[11px] leading-none" aria-hidden="true">
                        {entry.status === "done" ? "✓" : ""}
                      </span>
                      <span class={entry.status === "pending" ? "text-ink-muted" : "text-ink"}>
                        {entry.message}
                      </span>
                    </span>
                    <span
                      class={[
                        "shrink-0 font-bold uppercase tracking-[0.1em]",
                        entry.status === "done"
                          ? "text-pass"
                          : entry.status === "active"
                            ? "text-blue-black"
                            : "text-ink-muted",
                      ].join(" ")}
                    >
                      {entry.status === "done" ? "Done" : entry.status === "active" ? "Running" : "Queued"}
                    </span>
                  </li>
                )}
              </For>
            </ol>
          </div>
        </Show>
      </section>

      <Show when={result()}>
        {(report) => (
          <div class="stamp-in">
            <ReportView report={report()} />
          </div>
        )}
      </Show>
    </div>
  );
}
