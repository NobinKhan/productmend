import { createMemo, createSignal, For, Show } from "solid-js";
import { HeroSample } from "../components/HeroSample";
import { Turnstile } from "../components/Turnstile";
import { Alert } from "../components/ui/Alert";
import { Button } from "../components/ui/Button";
import { Card } from "../components/ui/Card";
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
  { value: "10 s", label: "from URL to a rewritten page" },
  { value: "3", label: "export formats: copy, HTML, JSON-LD" },
  { value: "0", label: "sign-ups to run your first audit" },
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
        setError("Something went wrong while auditing this page. Please try again.");
      }
    } finally {
      setRunning(false);
    }
  };

  return (
    <div class="space-y-10">
      <section
        aria-labelledby="hero-heading"
        class="grid gap-10 lg:grid-cols-[1.05fr_0.95fr] lg:items-center"
      >
        <div>
          <h1
            id="hero-heading"
            class="max-w-[18ch] text-[clamp(2.25rem,4.5vw,3.25rem)] font-extrabold leading-[1.08] tracking-[-0.035em] text-ink"
          >
            Turn any product page into a page that converts.
          </h1>
          <p class="mt-4 max-w-[30rem] text-[15px] leading-relaxed text-ink-secondary">
            Paste a live product URL. ProductMend scores the page for conversion, SEO and AI-search
            visibility, shows exactly where revenue leaks, and rewrites it — with a copy-paste
            schema kit.
          </p>
          <dl class="mt-7 space-y-2">
            <For each={FACTS}>
              {(fact) => (
                <div class="flex items-baseline gap-3">
                  <dt class="w-14 shrink-0 tabular font-mono text-lg font-semibold tracking-[-0.02em] text-ink">
                    {fact.value}
                  </dt>
                  <dd class="text-[12px] leading-snug text-ink-muted">{fact.label}</dd>
                </div>
              )}
            </For>
          </dl>
        </div>

        <HeroSample />
      </section>

      <Card>
        <form onSubmit={(event) => void submit(event)} class="space-y-4">
          <div>
            <label for="product-url" class="mb-1.5 block text-[13px] font-semibold text-ink">
              Product page URL
            </label>
            <div class="flex flex-col gap-2 sm:flex-row sm:items-stretch sm:gap-0 sm:rounded-[6px] sm:border sm:border-strong sm:bg-surface sm:shadow-[var(--shadow-field)] sm:focus-within:border-accent">
              <input
                id="product-url"
                type="url"
                required
                inputmode="url"
                autocomplete="url"
                placeholder="https://yourstore.com/products/example"
                value={url()}
                onInput={(event) => setUrl(event.currentTarget.value)}
                class="h-12 w-full rounded-[6px] border border-strong bg-surface px-3.5 font-mono text-[13px] text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none sm:min-w-0 sm:flex-1 sm:border-0 sm:shadow-none sm:focus:border-0"
              />
              <Button
                type="submit"
                size="lg"
                loading={running()}
                disabled={!canSubmit()}
                class="sm:h-12 sm:rounded-l-none sm:px-6"
              >
                {running() ? "Auditing…" : "Audit & Fix Page"}
              </Button>
            </div>
            <p class="mt-1.5 text-[12px] text-ink-muted">
              Two free audits per hour. No sign-up required.
            </p>
          </div>

          <div>
            <button
              type="button"
              class="text-[12px] font-semibold text-accent underline-offset-2 hover:underline"
              aria-expanded={showPaste() ? "true" : "false"}
              aria-controls="paste-html-panel"
              onClick={() => setShowPaste((open) => !open)}
            >
              {showPaste()
                ? "Hide HTML paste fallback"
                : "Store blocking scrapers? Paste the page HTML instead"}
            </button>
            <Show when={showPaste()}>
              <div id="paste-html-panel" class="mt-2">
                <label for="pasted-html" class="mb-1.5 block text-[12px] font-semibold text-ink-secondary">
                  Page HTML (view-source → copy all)
                </label>
                <textarea
                  id="pasted-html"
                  rows="6"
                  value={pastedHtml()}
                  onInput={(event) => setPastedHtml(event.currentTarget.value)}
                  class="w-full rounded-[6px] border border-strong bg-surface px-3 py-2 font-mono text-[12px] text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
                  placeholder="<!doctype html> …"
                />
              </div>
            </Show>
          </div>

          <div>
            <Turnstile
              onToken={(token) => setTurnstileToken(token)}
              onUnavailable={() => setTurnstileUnavailable(true)}
            />
            <Show when={turnstileUnavailable()}>
              <p class="text-[12px] text-ink-muted">
                Bot verification is unavailable right now — development mode will still run the
                audit.
              </p>
            </Show>
          </div>
        </form>

        <Show when={error()}>
          {(message) => (
            <div class="mt-4">
              <Alert tone="error" title="Audit failed">
                {message()}
              </Alert>
            </div>
          )}
        </Show>

        <Show when={steps().length > 0}>
          <div class="mt-5 rounded-[6px] border border-hairline bg-subtle px-4 py-3">
            <div class="flex items-baseline justify-between gap-3">
              <p class="text-[12px] font-semibold text-ink">
                {running() ? "Auditing your page" : error() ? "Stopped before finishing" : "Audit complete"}
              </p>
              <span class="tabular font-mono text-[11px] text-ink-muted">
                {completed()}/{steps().length}
              </span>
            </div>
            <div class="mt-2 h-1 w-full overflow-hidden rounded-full bg-hairline">
              <div
                class="h-full rounded-full bg-accent transition-[width] duration-300 ease-out"
                style={{ width: `${Math.round((completed() / steps().length) * 100)}%` }}
              />
            </div>
            <ol class="mt-3 space-y-1.5" aria-live="polite" aria-label="Audit progress">
              <For each={steps()}>
                {(entry) => (
                  <li class="flex items-center gap-2.5 text-[13px]">
                    <Show
                      when={entry.status === "done"}
                      fallback={
                        <Show
                          when={entry.status === "active"}
                          fallback={
                            <span
                              class="inline-block h-1.5 w-1.5 rounded-full bg-strong"
                              aria-hidden="true"
                            />
                          }
                        >
                          <span
                            class="inline-block h-1.5 w-1.5 animate-pulse rounded-full bg-accent"
                            aria-hidden="true"
                          />
                        </Show>
                      }
                    >
                      <svg
                        viewBox="0 0 24 24"
                        class="h-3.5 w-3.5 text-accent"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2.25"
                        stroke-linecap="round"
                        stroke-linejoin="round"
                        aria-hidden="true"
                      >
                        <path d="m5 13 4 4L19 7" />
                      </svg>
                    </Show>
                    <span
                      class={
                        entry.status === "pending"
                          ? "text-ink-muted"
                          : entry.status === "active"
                            ? "font-semibold text-ink"
                            : "text-ink-secondary"
                      }
                    >
                      {entry.message}…
                    </span>
                  </li>
                )}
              </For>
            </ol>
          </div>
        </Show>
      </Card>

      <Show when={result()}>
        {(report) => (
          <div class="rise-in">
            <ReportView report={report()} />
          </div>
        )}
      </Show>
    </div>
  );
}
