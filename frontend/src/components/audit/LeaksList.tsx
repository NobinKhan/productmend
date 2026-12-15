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
        <div class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1">
          <h2 class="text-[17px] font-bold tracking-[-0.02em]">Revenue leaks</h2>
          <span class="tabular text-[12px] text-ink-muted">
            {props.leaks.length} issue{props.leaks.length === 1 ? "" : "s"} found
          </span>
        </div>
      }
    >
      <ul class="divide-y divide-hairline">
        <For each={props.leaks}>
          {(leak) => (
            <li class="px-5 py-5">
              <div class="flex flex-wrap items-center gap-2">
                <Badge tone={SEVERITY_TONE[leak.severity]}>{leak.severity}</Badge>
                <Badge tone="neutral">{leak.category}</Badge>
                <h3 class="text-[14px] font-semibold leading-snug text-ink">{leak.title}</h3>
              </div>

              <figure class="mt-3 bg-subtle px-3 py-2.5">
                <figcaption class="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
                  Evidence from the page
                </figcaption>
                <blockquote class="mt-1 max-w-[65ch] font-mono text-[12px] leading-relaxed text-ink-secondary">
                  {leak.evidence}
                </blockquote>
              </figure>

              <dl class="mt-3 grid gap-4 sm:grid-cols-2">
                <div>
                  <dt class="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
                    Why it hurts
                  </dt>
                  <dd class="mt-1 max-w-[26rem] text-[13px] leading-relaxed text-ink-secondary">
                    {leak.why_it_hurts}
                  </dd>
                </div>
                <div>
                  <dt class="text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
                    The fix
                  </dt>
                  <dd class="mt-1 max-w-[26rem] text-[13px] leading-relaxed text-ink">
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
