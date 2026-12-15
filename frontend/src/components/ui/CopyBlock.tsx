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
    <div class="overflow-hidden rounded-[6px] border border-hairline">
      <div class="flex items-center justify-between gap-3 border-b border-hairline bg-subtle px-3 py-1.5">
        <span class="text-[11px] font-semibold uppercase tracking-[0.05em] text-ink-muted">
          {props.label ?? "Copy"}
        </span>
        <button
          type="button"
          class="rounded-[4px] px-2 py-1 text-[12px] font-semibold text-ink-secondary hover:bg-hairline hover:text-ink"
          onClick={() => void copy()}
          aria-live="polite"
        >
          <Show when={copied()} fallback={<Show when={failed()} fallback={<>Copy</>}>Copy failed</Show>}>
            Copied
          </Show>
        </button>
      </div>
      <pre
        class={[
          "max-w-[78ch] overflow-auto bg-surface px-3 py-2.5 font-mono text-[12px] leading-relaxed whitespace-pre-wrap text-ink",
          props.maxHeightClass ?? "max-h-72",
        ].join(" ")}
      >
        {props.value}
      </pre>
    </div>
  );
}
