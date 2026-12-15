import { For } from "solid-js";
import type { RevenueLeak } from "../../types/api";
import { Badge, type BadgeTone } from "../ui/Badge";
import { Card } from "../ui/Card";

export interface LeaksListProps {
  leaks: RevenueLeak[];
}

const SEVERITY_TONE: Record<RevenueLeak["severity"], BadgeTone> = {
  critical: "danger",
  high: "warn",
  medium: "neutral",
};

export function LeaksList(props: LeaksListProps) {
  return (
    <Card
      padded={false}
      header={
        <div class="flex items-center justify-between gap-3">
          <h2 class="text-base font-bold tracking-[-0.01em]">Revenue leaks</h2>
          <span class="text-[12px] text-ink-muted">
            {props.leaks.length} issue{props.leaks.length === 1 ? "" : "s"} found
          </span>
        </div>
      }
    >
      <ul class="divide-y divide-hairline">
        <For each={props.leaks}>
          {(leak) => (
            <li class="px-5 py-4">
              <div class="flex flex-wrap items-center gap-2">
                <Badge tone={SEVERITY_TONE[leak.severity]}>{leak.severity}</Badge>
                <Badge tone="neutral">{leak.category}</Badge>
                <h3 class="text-[14px] font-semibold text-ink">{leak.title}</h3>
              </div>
              <p class="mt-2 max-w-[65ch] border-l-2 border-strong bg-subtle px-3 py-2 font-mono text-[12px] leading-relaxed text-ink-secondary">
                {leak.evidence}
              </p>
              <dl class="mt-3 grid gap-2 sm:grid-cols-2">
                <div>
                  <dt class="text-[11px] font-semibold uppercase tracking-[0.05em] text-ink-muted">
                    Why it hurts
                  </dt>
                  <dd class="mt-0.5 max-w-[28rem] text-[13px] leading-relaxed text-ink-secondary">
                    {leak.why_it_hurts}
                  </dd>
                </div>
                <div>
                  <dt class="text-[11px] font-semibold uppercase tracking-[0.05em] text-ink-muted">
                    Fix
                  </dt>
                  <dd class="mt-0.5 max-w-[28rem] text-[13px] leading-relaxed text-ink">
                    {leak.fix_action}
                  </dd>
                </div>
              </dl>
            </li>
          )}
        </For>
      </ul>
    </Card>
  );
}
