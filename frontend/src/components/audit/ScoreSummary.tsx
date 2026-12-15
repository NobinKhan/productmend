import type { Scores } from "../../types/api";
import { Card } from "../ui/Card";
import { ScoreBar } from "../ui/ScoreBar";

export interface ScoreSummaryProps {
  scores: Scores;
  summary: string;
}

export function ScoreSummary(props: ScoreSummaryProps) {
  return (
    <Card
      header={
        <div class="flex items-center justify-between gap-4">
          <h2 class="text-base font-bold tracking-[-0.01em]">Audit score</h2>
          <span class="tabular font-mono text-2xl font-semibold text-ink">
            {props.scores.overall}
            <span class="text-sm text-ink-muted">/100</span>
          </span>
        </div>
      }
    >
      <p class="max-w-[32rem] text-[15px] leading-relaxed text-ink-secondary">
        {props.summary}
      </p>
      <div class="mt-5 grid gap-4 sm:grid-cols-3">
        <ScoreBar label="CRO" hint="Conversion" value={props.scores.cro} compact />
        <ScoreBar label="SEO" hint="Search" value={props.scores.seo} compact />
        <ScoreBar label="GEO" hint="AI search" value={props.scores.geo} compact />
      </div>
    </Card>
  );
}
