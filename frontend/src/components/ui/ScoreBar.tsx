import { createMemo } from "solid-js";

export interface ScoreBarProps {
  label: string;
  value: number;
  /** Optional caption under the label (e.g. "Conversion"). */
  hint?: string;
  compact?: boolean;
}

/** 0–100 numeric score with a crisp horizontal bar (DESIGN.md §4). */
export function ScoreBar(props: ScoreBarProps) {
  const clamped = createMemo(() => Math.max(0, Math.min(100, Math.round(props.value))));
  const barColor = createMemo(() => {
    const value = clamped();
    if (value >= 75) return "bg-accent";
    if (value >= 50) return "bg-warn";
    return "bg-danger";
  });
  const textColor = createMemo(() => {
    const value = clamped();
    if (value >= 75) return "text-accent";
    if (value >= 50) return "text-warn";
    return "text-danger";
  });

  return (
    <div class={props.compact ? "space-y-1" : "space-y-1.5"}>
      <div class="flex items-baseline justify-between gap-3">
        <div>
          <span class="text-[13px] font-semibold text-ink">{props.label}</span>
          {props.hint ? (
            <span class="ml-2 text-[11px] text-ink-muted">{props.hint}</span>
          ) : null}
        </div>
        <span class={["tabular font-mono text-sm font-semibold", textColor()].join(" ")}>
          {clamped()}
          <span class="text-ink-muted">/100</span>
        </span>
      </div>
      <div
        class="h-2 w-full overflow-hidden rounded-full bg-subtle"
        role="meter"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={clamped()}
        aria-label={props.label}
      >
        <div
          class={["h-full rounded-full transition-[width] duration-300 ease-out", barColor()].join(" ")}
          style={{ width: `${clamped()}%` }}
        />
      </div>
    </div>
  );
}
