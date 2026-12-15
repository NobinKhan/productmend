import type { JSX } from "@solidjs/web";
import { Show } from "solid-js";

export interface CardProps {
  header?: JSX.Element;
  footer?: JSX.Element;
  class?: string;
  padded?: boolean;
  children: JSX.Element;
}

/** Clean surface panel with a 1px hairline border (DESIGN.md §4). */
export function Card(props: CardProps) {
  return (
    <section
      class={[
        "rounded-[10px] border border-hairline bg-surface",
        props.class ?? "",
      ].join(" ")}
    >
      <Show when={props.header}>
        <header class="border-b border-hairline px-5 py-4">{props.header}</header>
      </Show>
      <div class={props.padded === false ? "" : "px-5 py-4"}>{props.children}</div>
      <Show when={props.footer}>
        <footer class="border-t border-hairline px-5 py-3">{props.footer}</footer>
      </Show>
    </section>
  );
}
