import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";

export interface CardProps {
  header?: JSX.Element;
  footer?: JSX.Element;
  class?: string;
  padded?: boolean;
  children: JSX.Element;
}

/** A form section: paper stock, ink rule, carbon header band. */
export function Card(props: CardProps) {
  return (
    <section class={["border border-rule-strong bg-paper", props.class ?? ""].join(" ")}>
      <Show when={props.header}>
        <header class="flex flex-wrap items-baseline justify-between gap-x-4 gap-y-1 border-b border-ink bg-carbon px-4 py-2.5">
          {props.header}
        </header>
      </Show>
      <div class={props.padded === false ? "" : "px-4 py-4"}>{props.children}</div>
      <Show when={props.footer}>
        <footer class="border-t border-rule-strong px-4 py-2">{props.footer}</footer>
      </Show>
    </section>
  );
}
