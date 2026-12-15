import { createEffect } from "solid-js";

declare global {
  interface Window {
    turnstile?: {
      render: (
        element: HTMLElement,
        options: {
          sitekey: string;
          callback?: (token: string) => void;
          "expired-callback"?: () => void;
          "error-callback"?: () => void;
          theme?: "light" | "dark" | "auto";
        },
      ) => string;
      remove: (widgetId: string) => void;
    };
  }
}

const SITE_KEY: string =
  (import.meta.env["VITE_TURNSTILE_SITE_KEY"] as string | undefined) ??
  // Documented always-pass test sitekey (Cloudflare Turnstile testing docs).
  "1x00000000000000000000AA";

export interface TurnstileProps {
  onToken: (token: string) => void;
  /** Called if the widget script never becomes available (offline/dev). */
  onUnavailable?: () => void;
}

/** Cloudflare Turnstile widget (explicit render, managed mode). */
export function Turnstile(props: TurnstileProps) {
  let container: HTMLDivElement | undefined;

  createEffect(
    () => undefined,
    () => {
      let widgetId: string | undefined;
      let attempts = 0;

      const interval = window.setInterval(() => {
        attempts += 1;
        const turnstile = window.turnstile;
        if (turnstile && container) {
          window.clearInterval(interval);
          widgetId = turnstile.render(container, {
            sitekey: SITE_KEY,
            theme: "light",
            callback: (token) => props.onToken(token),
            "expired-callback": () => props.onToken(""),
            "error-callback": () => props.onToken(""),
          });
        } else if (attempts > 40) {
          window.clearInterval(interval);
          props.onUnavailable?.();
        }
      }, 150);

      return () => {
        window.clearInterval(interval);
        if (widgetId && window.turnstile) {
          window.turnstile.remove(widgetId);
        }
      };
    },
  );

  return <div ref={container} class="min-h-[65px]" aria-label="Bot verification" />;
}
