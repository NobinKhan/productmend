import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";

export type AlertTone = "error" | "warning" | "info" | "success";

export interface AlertProps {
  tone?: AlertTone;
  title?: string;
  action?: JSX.Element;
  children?: JSX.Element;
}

const TONES: Record<AlertTone, { box: string; icon: string }> = {
  error: { box: "border-danger/30 bg-danger-soft text-danger", icon: "M12 9v4m0 4h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" },
  warning: { box: "border-warn/30 bg-warn-soft text-warn", icon: "M12 9v4m0 4h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z" },
  info: { box: "border-hairline bg-subtle text-ink-secondary", icon: "M12 8h.01M11 12h1v4h1" },
  success: { box: "border-accent/30 bg-accent-soft text-accent", icon: "m5 13 4 4L19 7" },
};

/** Inline banner with an optional action (DESIGN.md §4). */
export function Alert(props: AlertProps) {
  const tone = () => TONES[props.tone ?? "info"];
  return (
    <div
      role={props.tone === "error" ? "alert" : "status"}
      class={["flex items-start gap-3 rounded-[6px] border px-3.5 py-3 text-[13px]", tone().box].join(" ")}
    >
      <svg
        class="mt-0.5 h-4 w-4 shrink-0"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.75"
        stroke-linecap="round"
        stroke-linejoin="round"
        aria-hidden="true"
      >
        <path d={tone().icon} />
      </svg>
      <div class="min-w-0 flex-1">
        <Show when={props.title}>
          <p class="font-semibold">{props.title}</p>
        </Show>
        <Show when={props.children}>
          <div class="[&:not(:first-child)]:mt-0.5 leading-relaxed">{props.children}</div>
        </Show>
      </div>
      <Show when={props.action}>{props.action}</Show>
    </div>
  );
}
