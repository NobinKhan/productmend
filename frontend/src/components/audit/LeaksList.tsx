import { For } from "solid-js";
import type { RevenueLeak } from "../../types/api";
import { Card } from "../ui/Card";

export interface LeaksListProps {
  leaks: RevenueLeak[];
}

/** Failed checks, written as ruled inspection rows. */
export function LeaksList(props: LeaksListProps) {
  return (
    <Card
      padded={false}
      header={
        <>
          <h2 class="font-mono text-[12px] font-bold uppercase tracking-[0.12em] text-ink">
            Section 2 · Failed checks
          </h2>
          <span class="tabular font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
            {props.leaks.length} finding{props.leaks.length === 1 ? "" : "s"}
          </span>
        </>
      }
    >
      <ul>
        <For each={props.leaks}>
          {(leak) => (
            <li class="rule-row px-4 py-4 last:border-b-0">
              <div class="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                <span class="inline-block h-3 w-3 shrink-0 border border-ink align-[-2px]" aria-hidden="true" />
                <span class="font-mono text-[12px] font-bold uppercase tracking-[0.1em] text-stamp-red">
                  ✕ {leak.severity}
                </span>
                <span class="font-mono text-[12px] uppercase tracking-[0.12em] text-ink-muted">
                  {leak.category}
                </span>
                <h3 class="font-display text-[15px] font-bold leading-snug text-ink">{leak.title}</h3>
              </div>

              <div class="mt-2 grid gap-3 sm:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
                <div>
                  <p class="form-label">Measured</p>
                  <blockquote class="mt-1 border-l-0 border border-rule bg-carbon px-2.5 py-1.5 font-mono text-[12px] leading-relaxed text-ink-secondary">
                    {leak.evidence}
                  </blockquote>
                </div>
                <div>
                  <p class="form-label">Correction</p>
                  <p class="mt-1 max-w-[30rem] text-[13px] leading-relaxed text-ink">
                    {leak.fix_action}
                  </p>
                </div>
              </div>
              <p class="mt-2 max-w-[60rem] text-[12px] leading-relaxed text-ink-muted">
                <span class="font-mono text-[12px] font-bold uppercase tracking-[0.1em]">
                  Why it costs sales ·{" "}
                </span>
                {leak.why_it_hurts}
              </p>
            </li>
          )}
        </For>
      </ul>
    </Card>
  );
}
