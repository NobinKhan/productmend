import { createEffect, createSignal, Show } from "solid-js";
import { BrandMark } from "../components/Brand";
import { Alert } from "../components/ui/Alert";
import { ApiError, api } from "../lib/api";
import type { AuditResponse } from "../types/api";
import { ReportView } from "./ReportView";

export interface PublicReportProps {
  token: string;
}

/** Read-only public share view served at `/r/:token`. */
export function PublicReport(props: PublicReportProps) {
  const [report, setReport] = createSignal<AuditResponse | null>(null);
  const [error, setError] = createSignal<string | null>(null);
  const [loading, setLoading] = createSignal(true);

  createEffect(
    () => props.token,
    (token) => {
      let cancelled = false;
      setLoading(true);
      setError(null);

      void api
        .getPublicReport(token)
        .then((loaded) => {
          if (!cancelled) setReport(loaded);
        })
        .catch((caught: unknown) => {
          if (cancelled) return;
          setError(
            caught instanceof ApiError
              ? caught.message
              : "This report could not be loaded.",
          );
        })
        .finally(() => {
          if (!cancelled) setLoading(false);
        });

      return () => {
        cancelled = true;
      };
    },
  );

  return (
    <div class="space-y-5">
      <div class="flex items-end justify-between gap-4 border-b-2 border-ink pb-2">
        <div class="flex items-center gap-3">
          <BrandMark class="h-9 w-9 shrink-0" />
          <div>
            <h1 class="font-display text-[clamp(1.5rem,3vw,2rem)] font-extrabold uppercase leading-none tracking-[-0.01em] text-ink">
              Product page audit
            </h1>
            <p class="mt-1 font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
              Prepared with ProductMend
            </p>
          </div>
        </div>
        <span class="stamp hidden text-ink-muted sm:inline">Filed</span>
      </div>

      <Show when={loading()}>
        <p class="text-[13px] text-ink-muted" role="status">
          Loading report…
        </p>
      </Show>

      <Show when={error()}>
        {(message) => (
          <Alert tone="error" title="Report unavailable">
            {message()}
          </Alert>
        )}
      </Show>

      <Show when={report()}>
        {(loaded) => <ReportView report={loaded()} publicView />}
      </Show>
    </div>
  );
}
