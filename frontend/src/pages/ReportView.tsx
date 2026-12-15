import { Show } from "solid-js";
import { BeforeAfterPreview } from "../components/audit/BeforeAfterPreview";
import { ExportTabs } from "../components/audit/ExportTabs";
import { LeaksList } from "../components/audit/LeaksList";
import { ScoreSummary } from "../components/audit/ScoreSummary";
import { Card } from "../components/ui/Card";
import { CopyBlock } from "../components/ui/CopyBlock";
import { publicReportUrl } from "../lib/api";
import type { AuditResponse } from "../types/api";

export interface ReportViewProps {
  report: AuditResponse;
  /** Hide workspace-only affordances on the public /r/:token view. */
  publicView?: boolean;
}

/** The audit report as one filed inspection sheet. */
export function ReportView(props: ReportViewProps) {
  return (
    <div class="sheet">
      <div class="carbon-band flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 px-4 py-2.5">
        <span class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
          Form PM-200 · Product page audit report
        </span>
        <span class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
          {props.publicView ? "Public copy" : "Workspace copy"}
        </span>
      </div>

      <div class="flex flex-wrap items-baseline justify-between gap-x-6 gap-y-1 border-b border-rule px-4 py-2.5">
        <a
          href={props.report.target_url}
          target="_blank"
          rel="noreferrer noopener"
          class="min-w-0 max-w-full truncate font-mono text-[12px] font-medium text-blue-black hover:underline"
        >
          {props.report.target_url}
        </a>
        <dl class="flex flex-wrap items-baseline gap-x-4 gap-y-1 font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">
          <div class="flex gap-1">
            <dt>Model</dt>
            <dd class="text-ink-secondary">{props.report.model_used}</dd>
          </div>
          <div class="flex gap-1">
            <dt>Latency</dt>
            <dd class="tabular text-ink-secondary">{(props.report.latency_ms / 1000).toFixed(1)}s</dd>
          </div>
          <Show when={props.report.created_at}>
            <div class="flex gap-1">
              <dt>Filed</dt>
              <dd class="tabular text-ink-secondary">{props.report.created_at}</dd>
            </div>
          </Show>
        </dl>
      </div>

      <div class="space-y-4 p-4">
        <ScoreSummary scores={props.report.scores} summary={props.report.summary} />

        <LeaksList leaks={props.report.revenue_leaks} />

        <BeforeAfterPreview
          extracted={props.report.extracted}
          rewritten={props.report.rewritten_page}
          leaks={props.report.revenue_leaks}
        />

        <Card
          header={
            <>
              <h2 class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink">
                Section 4 · Attachments
              </h2>
              <span class="font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
                Copy · HTML · JSON-LD
              </span>
            </>
          }
        >
          <ExportTabs
            rewritten={props.report.rewritten_page}
            kit={props.report.seo_geo_kit}
            extracted={props.report.extracted}
          />
        </Card>

        <Show when={!props.publicView && props.report.public_token}>
          {(token) => (
            <Card
              header={
                <>
                  <h2 class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink">
                    Section 5 · Distribution
                  </h2>
                  <span class="font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
                    Expires in 24 hours
                  </span>
                </>
              }
            >
              <p class="mb-2 max-w-[32rem] text-[13px] leading-relaxed text-ink-secondary">
                Anyone with this link can read this report — no workspace data is exposed.
              </p>
              <CopyBlock label="Public report URL" value={publicReportUrl(token())} maxHeightClass="max-h-24" />
            </Card>
          )}
        </Show>
      </div>

      <footer class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-t-2 border-ink px-4 py-2">
        <span class="font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">
          Inspector · ProductMend{props.publicView ? " · prepared with ProductMend" : ""}
        </span>
        <span class="font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">Page 1 of 1</span>
      </footer>
    </div>
  );
}
