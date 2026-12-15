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

/** Form tabs: mono caps, 2px ink underline, keyboard navigation from ui-sdk. */
export function Tabs(props: TabsProps) {
  const initial = () => props.defaultValue ?? props.items[0]?.value;

  return (
    <div class={props.class}>
      <UiTabs defaultValue={initial()}>
        <TabsList aria-label={props.label} class="flex gap-1 border-b-2 border-ink">
          <For each={props.items}>
            {(item) => (
              <TabsTab
                value={item.value}
                class={(state) =>
                  [
                    "relative -mb-0.5 inline-flex min-h-11 items-center border-b-2 px-3 py-2 font-mono text-[11px] font-bold uppercase tracking-[0.1em]",
                    state.selected
                      ? "border-stamp-red text-ink"
                      : "border-transparent text-ink-muted hover:text-ink",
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
