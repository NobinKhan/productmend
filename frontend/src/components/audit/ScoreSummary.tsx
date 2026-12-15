import { createMemo } from "solid-js";
import type { Scores } from "../../types/api";
import { Card } from "../ui/Card";
import { ScoreBar } from "../ui/ScoreBar";

export interface ScoreSummaryProps {
  scores: Scores;
  summary: string;
}

export function ScoreSummary(props: ScoreSummaryProps) {
  const failed = createMemo(() => props.scores.overall < 50);

  return (
    <Card
      header={
        <>
          <h2 class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink">
            Section 1 · Verdict
          </h2>
          <span class="font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
            Weighted overall grade
          </span>
        </>
      }
    >
      <div class="flex flex-col gap-6 sm:flex-row sm:items-start sm:gap-10">
        <div class="shrink-0">
          <p class="flex items-baseline gap-1">
            <span
              class={[
                "tabular font-mono text-[56px] font-bold leading-none",
                failed() ? "text-stamp-red" : "text-pass",
              ].join(" ")}
            >
              {props.scores.overall}
            </span>
            <span class="font-mono text-[13px] text-ink-muted">/100</span>
          </p>
          <span class={["stamp mt-2", failed() ? "text-stamp-red" : "text-pass"].join(" ")}>
            {failed() ? "Fail" : "Pass"}
          </span>
        </div>

        <div class="min-w-0 flex-1">
          <h3 class="font-display text-[17px] font-bold tracking-[-0.01em] text-ink">
            Inspector's note
          </h3>
          <p class="mt-1 max-w-[32rem] text-[14px] leading-relaxed text-ink-secondary">
            {props.summary}
          </p>
          <div class="mt-4 grid gap-x-8 gap-y-3 border-t border-rule pt-3 sm:grid-cols-3">
            <ScoreBar label="CRO" hint="Conversion" value={props.scores.cro} compact />
            <ScoreBar label="SEO" hint="Search" value={props.scores.seo} compact />
            <ScoreBar label="GEO" hint="AI search" value={props.scores.geo} compact />
          </div>
        </div>
      </div>
    </Card>
  );
}
