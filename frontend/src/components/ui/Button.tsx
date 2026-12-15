import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
export type ButtonSize = "sm" | "md" | "lg";

export interface ButtonProps {
  variant?: ButtonVariant;
  size?: ButtonSize;
  loading?: boolean;
  disabled?: boolean;
  type?: "button" | "submit";
  onClick?: (event: MouseEvent) => void;
  class?: string;
  "aria-label"?: string;
  children: JSX.Element;
}

const BASE =
  "inline-flex items-center justify-center gap-2 rounded-[6px] font-semibold " +
  "select-none disabled:cursor-not-allowed disabled:opacity-55";

const VARIANTS: Record<ButtonVariant, string> = {
  primary: "bg-accent text-white hover:bg-accent-hover",
  secondary: "bg-surface text-ink border border-strong hover:bg-subtle",
  ghost: "bg-transparent text-ink-secondary hover:bg-subtle hover:text-ink",
  danger: "bg-danger text-white hover:opacity-90",
};

const SIZES: Record<ButtonSize, string> = {
  sm: "h-9 px-3 text-[13px]",
  md: "h-11 px-4 text-sm",
  lg: "h-12 px-5 text-[15px]",
};

export function Button(props: ButtonProps) {
  const variant = () => props.variant ?? "primary";
  const size = () => props.size ?? "md";
  const classes = () =>
    [BASE, VARIANTS[variant()], SIZES[size()], props.class ?? ""].join(" ");

  return (
    <button
      type={props.type ?? "button"}
      class={classes()}
      disabled={props.disabled || props.loading}
      aria-busy={props.loading ? "true" : undefined}
      aria-label={props["aria-label"]}
      onClick={(event) => props.onClick?.(event)}
    >
      <Show when={props.loading}>
        <svg
          class="h-4 w-4 animate-spin"
          viewBox="0 0 24 24"
          fill="none"
          aria-hidden="true"
        >
          <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-opacity="0.25" stroke-width="3" />
          <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="3" stroke-linecap="round" />
        </svg>
      </Show>
      {props.children}
    </button>
  );
}
