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
      <div class="flex items-start justify-between gap-4 border-b border-hairline px-5 py-4">
        <h2 class="text-base font-bold tracking-[-0.01em]">{props.title}</h2>
        <button
          type="button"
          class="rounded-[4px] px-2 py-1 text-sm text-ink-muted hover:bg-subtle hover:text-ink"
          aria-label="Close dialog"
          onClick={() => props.onClose()}
        >
          ✕
        </button>
      </div>
      <div class="px-5 py-4">{props.children}</div>
    </dialog>
  );
}
