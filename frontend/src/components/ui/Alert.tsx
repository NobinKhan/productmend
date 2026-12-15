import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";

export type AlertTone = "error" | "warning" | "info" | "success";

export interface AlertProps {
  tone?: AlertTone;
  title?: string;
  action?: JSX.Element;
  children?: JSX.Element;
}

const TONES: Record<AlertTone, string> = {
  error: "border-stamp-red bg-stamp-red-soft text-stamp-red",
  warning: "border-stamp-red bg-stamp-red-soft text-stamp-red",
  info: "border-rule-strong bg-carbon text-ink-secondary",
  success: "border-pass bg-pass-soft text-pass",
};

/** Ruled notice box with a stamped title. */
export function Alert(props: AlertProps) {
  return (
    <div
      role={props.tone === "error" ? "alert" : "status"}
      class={["border-l-0 border-2 px-3.5 py-2.5 text-[13px]", TONES[props.tone ?? "info"]].join(" ")}
    >
      <div class="flex items-start gap-3">
        <span class="mt-0.5 font-mono text-[11px] font-bold uppercase tracking-[0.12em]">
          {props.tone === "error" ? "!" : props.tone === "success" ? "✓" : "i"}
        </span>
        <div class="min-w-0 flex-1">
          <Show when={props.title}>
            <p class="font-mono text-[11px] font-bold uppercase tracking-[0.1em]">{props.title}</p>
          </Show>
          <Show when={props.children}>
            <div class="mt-1 leading-relaxed [&:not(:first-child)]:mt-0.5">{props.children}</div>
          </Show>
        </div>
        <Show when={props.action}>{props.action}</Show>
      </div>
    </div>
  );
}
