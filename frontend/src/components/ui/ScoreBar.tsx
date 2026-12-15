import { createMemo } from "solid-js";

export interface ScoreBarProps {
  label: string;
  value: number;
  /** Optional caption under the label (e.g. "Conversion"). */
  hint?: string;
  compact?: boolean;
}

/** Measured score row: label, tabular value, and a square meter. */
export function ScoreBar(props: ScoreBarProps) {
  const clamped = createMemo(() => Math.max(0, Math.min(100, Math.round(props.value))));
  const barColor = createMemo(() => (clamped() >= 50 ? "bg-blue-black" : "bg-stamp-red"));
  const textColor = createMemo(() => (clamped() >= 50 ? "text-blue-black" : "text-stamp-red"));

  return (
    <div class={props.compact ? "space-y-1" : "space-y-1.5"}>
      <div class="flex items-baseline justify-between gap-3">
        <div class="font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">
          <span class="font-bold text-ink">{props.label}</span>
          {props.hint ? <span class="ml-2 normal-case tracking-normal">{props.hint}</span> : null}
        </div>
        <span class={["tabular font-mono text-sm font-bold", textColor()].join(" ")}>
          {clamped()}
          <span class="text-ink-muted">/100</span>
        </span>
      </div>
      <div
        class="h-2 w-full border border-rule-strong bg-paper"
        role="meter"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={clamped()}
        aria-label={props.label}
      >
        <div
          class={["h-full transition-[width] duration-300 ease-out", barColor()].join(" ")}
          style={{ width: `${clamped()}%` }}
        />
      </div>
    </div>
  );
}
