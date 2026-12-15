import { createMemo, For, Show } from "solid-js";
import { createSignal } from "solid-js";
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
                // Everything before the active step is done.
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
    <div class="space-y-8">
      <section aria-labelledby="hero-heading" class="max-w-3xl">
        <h1
          id="hero-heading"
          class="text-[clamp(2rem,4vw,3rem)] font-bold leading-[1.12] tracking-[-0.025em] text-ink"
        >
          Turn any product page into a page that converts.
        </h1>
        <p class="mt-3 max-w-[32rem] text-[15px] leading-relaxed text-ink-secondary">
          Paste a live product URL. ProductMend scores the page for conversion, SEO and AI-search
          visibility, shows exactly where revenue leaks, and rewrites it — with a copy-paste
          schema kit — in about ten seconds.
        </p>
      </section>

      <Card>
        <form onSubmit={(event) => void submit(event)} class="space-y-4">
          <div>
            <label for="product-url" class="mb-1.5 block text-[13px] font-semibold text-ink">
              Product page URL
            </label>
            <div class="flex flex-col gap-2 sm:flex-row">
              <input
                id="product-url"
                type="url"
                required
                inputmode="url"
                autocomplete="url"
                placeholder="https://yourstore.com/products/example"
                value={url()}
                onInput={(event) => setUrl(event.currentTarget.value)}
                class="h-11 w-full rounded-[6px] border border-strong bg-surface px-3 font-mono text-[13px] text-ink placeholder:text-ink-muted focus:border-accent focus:outline-none"
              />
              <Button type="submit" size="lg" loading={running()} disabled={!canSubmit()}>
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
              {showPaste() ? "Hide HTML paste fallback" : "Store blocking scrapers? Paste the page HTML instead"}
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
          <ol class="mt-5 space-y-2" aria-live="polite" aria-label="Audit progress">
            <For each={steps()}>
              {(entry) => (
                <li class="flex items-center gap-3 text-[13px]">
                  <Show
                    when={entry.status === "done"}
                    fallback={
                      <Show
                        when={entry.status === "active"}
                        fallback={
                          <span
                            class="inline-block h-2 w-2 rounded-full bg-strong"
                            aria-hidden="true"
                          />
                        }
                      >
                        <span
                          class="inline-block h-2 w-2 animate-pulse rounded-full bg-accent"
                          aria-hidden="true"
                        />
                      </Show>
                    }
                  >
                    <svg
                      viewBox="0 0 24 24"
                      class="h-4 w-4 text-accent"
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
        </Show>
      </Card>

      <Show when={result()}>
        {(report) => <ReportView report={report()} />}
      </Show>
    </div>
  );
}
