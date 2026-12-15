import { createSignal, onCleanup, Show } from "solid-js";

export interface CopyBlockProps {
  /** Short label shown above the block (e.g. "Product JSON-LD"). */
  label?: string;
  value: string;
  /** Max height before the block scrolls. */
  maxHeightClass?: string;
}

/** Monospace preview with a one-click copy button (DESIGN.md §4). */
export function CopyBlock(props: CopyBlockProps) {
  const [copied, setCopied] = createSignal(false);
  const [failed, setFailed] = createSignal(false);
  let resetTimer: number | undefined;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(props.value);
      setCopied(true);
      setFailed(false);
      window.clearTimeout(resetTimer);
      resetTimer = window.setTimeout(() => setCopied(false), 2000);
    } catch {
      setFailed(true);
    }
  };

  onCleanup(() => window.clearTimeout(resetTimer));

  return (
    <div class="overflow-hidden rounded-[6px] bg-subtle">
      <div class="flex items-center justify-between gap-3 border-b border-hairline px-3 py-1.5">
        <span class="truncate text-[11px] font-semibold uppercase tracking-[0.08em] text-ink-muted">
          {props.label ?? "Copy"}
        </span>
        <button
          type="button"
          class="shrink-0 rounded-[4px] border border-transparent px-2 py-1 text-[12px] font-semibold text-ink-secondary hover:border-hairline hover:bg-surface hover:text-ink"
          onClick={() => void copy()}
          aria-live="polite"
        >
          <Show when={copied()} fallback={<Show when={failed()} fallback={<>Copy</>}>Copy failed</Show>}>
            <span class="inline-flex items-center gap-1 text-accent">
              <svg
                viewBox="0 0 24 24"
                class="h-3.5 w-3.5"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
              >
                <path d="m5 13 4 4L19 7" />
              </svg>
              Copied
            </span>
          </Show>
        </button>
      </div>
      <pre
        class={[
          "max-w-[78ch] overflow-auto px-3 py-2.5 font-mono text-[12px] leading-relaxed whitespace-pre-wrap text-ink",
          props.maxHeightClass ?? "max-h-72",
        ].join(" ")}
      >
        {props.value}
      </pre>
    </div>
  );
}
