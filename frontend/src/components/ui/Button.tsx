import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";
import { Button as UiButton } from "@ui-sdk/solid/button";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

export interface ButtonProps {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
  disabled?: boolean;
  type?: "button" | "submit";
  /** Return a Promise to keep the button pending until it settles. */
  onClick?: (event: MouseEvent) => void | Promise<unknown>;
  class?: string;
  "aria-label"?: string;
  children: JSX.Element;
}

const BASE =
  "inline-flex items-center justify-center gap-2 rounded-[2px] font-mono font-semibold uppercase " +
  "tracking-[0.08em] select-none active:translate-y-px disabled:cursor-not-allowed disabled:opacity-50 " +
  "disabled:active:translate-y-0";

const VARIANTS: Record<ButtonVariant, string> = {
  primary: "bg-ink text-paper border border-ink hover:bg-blue-black hover:border-blue-black",
  secondary: "bg-paper text-ink border border-ink hover:bg-carbon",
  ghost: "bg-transparent text-ink-secondary border border-transparent hover:border-rule hover:text-ink",
  danger: "bg-stamp-red text-paper border border-stamp-red hover:opacity-90",
};

const SIZES: Record<ButtonSize, string> = {
  sm: "h-8 px-3 text-[11px]",
  md: "h-10 px-4 text-[11px]",
  lg: "h-11 px-5 text-[12px]",
};

export function Button(props: ButtonProps) {
  const variant = () => props.variant ?? "primary";
  const size = () => props.size ?? "md";
  const classes = () =>
    [BASE, VARIANTS[variant()], SIZES[size()], props.class ?? ""].join(" ");

  return (
    <UiButton
      type={props.type ?? "button"}
      class={classes()}
      disabled={props.disabled || props.loading}
      aria-label={props["aria-label"]}
      aria-busy={props.loading ? "true" : undefined}
      pendingAnnouncement="Working"
      onClick={(event) => props.onClick?.(event)}
    >
      <Show when={props.loading}>
        <svg class="h-3.5 w-3.5 animate-spin" viewBox="0 0 24 24" fill="none" aria-hidden="true">
          <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-opacity="0.3" stroke-width="3" />
          <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
        </svg>
      </Show>
      {props.children}
    </UiButton>
  );
}
