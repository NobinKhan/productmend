import { createSignal, onCleanup, Show } from "solid-js";

export interface CopyBlockProps {
  /** Short label shown above the block (e.g. "Product JSON-LD"). */
  label?: string;
  value: string;
  /** Max height before the block scrolls. */
  maxHeightClass?: string;
}

/** Attached-document block: carbon header, ruled body, mono copy. */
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
    <div class="border border-rule-strong bg-paper">
      <div class="flex items-center justify-between gap-3 border-b border-rule-strong bg-carbon px-3 py-1.5">
        <span class="truncate font-mono text-[11px] font-bold uppercase tracking-[0.12em] text-ink-secondary">
          {props.label ?? "Copy"}
        </span>
        <button
          type="button"
          class="shrink-0 border border-transparent px-2 py-0.5 font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-ink-secondary hover:border-ink hover:text-ink"
          onClick={() => void copy()}
          aria-live="polite"
        >
          <Show when={copied()} fallback={<Show when={failed()} fallback={<>Copy</>}>Failed</Show>}>
            <span class="text-pass">Copied ✓</span>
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
