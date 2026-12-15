import type { JSX } from "@solidjs/web";

export type BadgeTone = "success" | "warn" | "danger" | "neutral";

export interface BadgeProps {
  tone?: BadgeTone;
  class?: string;
  children: JSX.Element;
}

const TONES: Record<BadgeTone, string> = {
  success: "bg-accent-soft text-accent border border-accent/25",
  warn: "bg-warn-soft text-warn border border-warn/25",
  danger: "bg-danger-soft text-danger border border-danger/25",
  neutral: "bg-subtle text-ink-secondary border border-hairline",
};

/** Small pill label. */
export function Badge(props: BadgeProps) {
  return (
    <span
      class={[
        "inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-semibold uppercase tracking-[0.04em]",
        TONES[props.tone ?? "neutral"],
        props.class ?? "",
      ].join(" ")}
    >
      {props.children}
    </span>
  );
}
