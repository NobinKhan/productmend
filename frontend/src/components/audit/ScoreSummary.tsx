import { createMemo } from "solid-js";
import type { Scores } from "../../types/api";
import { Card } from "../ui/Card";
import { ScoreBar } from "../ui/ScoreBar";

export interface ScoreSummaryProps {
  scores: Scores;
  summary: string;
}

export function ScoreSummary(props: ScoreSummaryProps) {
  const tone = createMemo(() => {
    const value = props.scores.overall;
    if (value >= 75) return "text-accent";
    if (value >= 50) return "text-warn";
    return "text-danger";
  });

  return (
    <Card>
      <div class="flex flex-col gap-6 md:flex-row md:items-start md:gap-10">
        <div class="shrink-0">
          <p class="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
            Overall score
          </p>
          <p class={["tabular mt-1 flex items-baseline gap-1 font-mono", tone()].join(" ")}>
            <span class="text-[56px] font-semibold leading-none tracking-[-0.03em]">
              {props.scores.overall}
            </span>
            <span class="text-sm font-medium text-ink-muted">/100</span>
          </p>
        </div>

        <div class="min-w-0 flex-1">
          <h2 class="text-[15px] font-bold tracking-[-0.01em]">What is costing you sales</h2>
          <p class="mt-1 max-w-[30rem] text-[14px] leading-relaxed text-ink-secondary">
            {props.summary}
          </p>
          <div class="mt-4 grid gap-x-8 gap-y-3 sm:grid-cols-3">
            <ScoreBar label="CRO" hint="Conversion" value={props.scores.cro} compact />
            <ScoreBar label="SEO" hint="Search" value={props.scores.seo} compact />
            <ScoreBar label="GEO" hint="AI search" value={props.scores.geo} compact />
          </div>
        </div>
      </div>
    </Card>
  );
}
