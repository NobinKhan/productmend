import type { JSX } from "@solidjs/web";

export type BadgeTone = "success" | "warn" | "danger" | "neutral";

export interface BadgeProps {
  tone?: BadgeTone;
  class?: string;
  children: JSX.Element;
}

const TONES: Record<BadgeTone, string> = {
  success: "border-pass text-pass bg-pass-soft",
  warn: "border-stamp-red text-stamp-red bg-stamp-red-soft",
  danger: "border-stamp-red text-stamp-red bg-stamp-red-soft",
  neutral: "border-rule-strong text-ink-secondary bg-carbon",
};

/** Form chip: square, mono, tracked caps — never a pill in this world. */
export function Badge(props: BadgeProps) {
  return (
    <span
      class={[
        "inline-flex items-center gap-1 rounded-[1px] border px-1.5 py-0.5 font-mono text-[11px] font-bold uppercase tracking-[0.1em]",
        TONES[props.tone ?? "neutral"],
        props.class ?? "",
      ].join(" ")}
    >
      {props.children}
    </span>
  );
}
