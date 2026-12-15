import type { JSX } from "@solidjs/web";
import { For } from "solid-js";
import {
  Tabs as UiTabs,
  TabsList,
  TabsPanel,
  TabsTab,
} from "@ui-sdk/solid/tabs";

export interface TabItem {
  value: string;
  label: string;
  content: JSX.Element;
}

export interface TabsProps {
  /** Accessible name for the tab list. */
  label: string;
  items: TabItem[];
  defaultValue?: string;
  class?: string;
}

/**
 * Keyboard-accessible tabs built on `@ui-sdk/solid/tabs` (verified
 * Solid 2-compatible: peer deps `solid-js ^2.0.0`, built with Solid 2
 * `ownedWrite`/`transparent` APIs). Arrow keys, Home/End and focus
 * management come from the primitive.
 */
export function Tabs(props: TabsProps) {
  const initial = () => props.defaultValue ?? props.items[0]?.value;

  return (
    <div class={props.class}>
      <UiTabs defaultValue={initial()}>
        <TabsList
          aria-label={props.label}
          class="flex gap-1 border-b border-hairline"
        >
          <For each={props.items}>
            {(item) => (
              <TabsTab
                value={item.value}
                class={(state) =>
                  [
                    "relative -mb-px inline-flex min-h-11 items-center border-b-2 px-3 py-2 text-[13px] font-semibold",
                    state.selected
                      ? "border-accent text-accent"
                      : "border-transparent text-ink-secondary hover:text-ink",
                  ].join(" ")
                }
              >
                {item.label}
              </TabsTab>
            )}
          </For>
        </TabsList>
        <For each={props.items}>
          {(item) => (
            <TabsPanel value={item.value} class="pt-4">
              {item.content}
            </TabsPanel>
          )}
        </For>
      </UiTabs>
    </div>
  );
}
