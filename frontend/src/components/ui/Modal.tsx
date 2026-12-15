import type { JSX } from "@solidjs/web";
import { createEffect, onCleanup } from "solid-js";

export interface ModalProps {
  open: boolean;
  title: string;
  onClose: () => void;
  children: JSX.Element;
}

/**
 * Native `<dialog>` modal — gives us focus trapping, Escape-to-close and
 * focus restoration for free, styled through app.css tokens.
 */
export function Modal(props: ModalProps) {
  let dialog: HTMLDialogElement | undefined;

  // Solid 2 effects have two phases: compute tracks `props.open`,
  // apply runs untracked and performs the imperative DOM work.
  createEffect(
    () => props.open,
    (open) => {
      const element = dialog;
      if (!element) return;
      if (open && !element.open) {
        element.showModal();
      } else if (!open && element.open) {
        element.close();
      }
    },
  );

  onCleanup(() => {
    if (dialog?.open) dialog.close();
  });

  return (
    <dialog
      ref={dialog}
      aria-label={props.title}
      onClose={() => props.onClose()}
      onClick={(event) => {
        // Backdrop click closes (clicks on the dialog box itself don't bubble here).
        if (event.target === dialog) props.onClose();
      }}
    >
      <div class="flex items-start justify-between gap-4 border-b border-ink bg-carbon px-5 py-3">
        <h2 class="font-mono text-[11px] font-bold uppercase tracking-[0.12em]">{props.title}</h2>
        <button
          type="button"
          class="border border-transparent px-2 py-0.5 font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-ink-muted hover:border-ink hover:text-ink"
          aria-label="Close dialog"
          onClick={() => props.onClose()}
        >
          Close
        </button>
      </div>
      <div class="px-5 py-4">{props.children}</div>
    </dialog>
  );
}
