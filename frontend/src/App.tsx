import { createEffect, createMemo, createSignal, Show } from "solid-js";
import { Brand } from "./components/Brand";
import { Landing } from "./pages/Landing";
import { PublicReport } from "./pages/PublicReport";

/** Path-based routing for the Day-2 surface: `/` and `/r/:token`. */
export function App() {
  const [path, setPath] = createSignal(window.location.pathname);

  createEffect(
    () => undefined,
    () => {
      const onPopState = () => setPath(window.location.pathname);
      window.addEventListener("popstate", onPopState);
      return () => window.removeEventListener("popstate", onPopState);
    },
  );

  const publicToken = createMemo(() => {
    const match = /^\/r\/([^/]+)\/?$/.exec(path());
    return match?.[1] ?? null;
  });

  const isLanding = createMemo(() => path() === "/" || path() === "");

  return (
    <div class="flex min-h-dvh flex-col bg-canvas">
      <a
        href="#main"
        class="absolute left-4 top-4 z-50 -translate-y-24 rounded-[6px] bg-surface px-3 py-2 text-sm font-semibold shadow-[var(--shadow-panel)] transition-transform focus:translate-y-0"
      >
        Skip to content
      </a>

      <header class="border-b border-hairline bg-surface">
        <div class="mx-auto flex max-w-6xl items-center justify-between gap-4 px-4 py-3 sm:px-6">
          <a href="/" class="flex items-center gap-2.5" aria-label="ProductMend home">
            <Brand />
            <span class="hidden text-[12px] text-ink-muted sm:inline">
              CRO · SEO · AI-search audits
            </span>
          </a>
          <nav aria-label="Primary">
            <a
              href="/"
              class="rounded-[6px] px-2.5 py-1.5 text-[13px] font-semibold text-ink-secondary hover:bg-subtle hover:text-ink"
            >
              New audit
            </a>
          </nav>
        </div>
      </header>

      <main id="main" class="mx-auto w-full max-w-6xl flex-1 px-4 py-8 sm:px-6 sm:py-10">
        <Show when={isLanding()}>
          <Landing />
        </Show>

        <Show when={publicToken()}>
          {(token) => <PublicReport token={token()} />}
        </Show>

        <Show when={!isLanding() && !publicToken()}>
          <div class="mx-auto max-w-md py-16 text-center">
            <h1 class="text-xl font-bold tracking-[-0.02em]">Page not found</h1>
            <p class="mt-2 text-[14px] text-ink-secondary">
              This link does not point to a ProductMend page.
            </p>
            <a
              href="/"
              class="mt-4 inline-block rounded-[6px] bg-accent px-4 py-2.5 text-sm font-semibold text-white shadow-[var(--shadow-field)] hover:bg-accent-hover"
            >
              Run a free audit
            </a>
          </div>
        </Show>
      </main>

      <footer class="border-t border-hairline">
        <div class="mx-auto flex max-w-6xl flex-wrap items-baseline justify-between gap-2 px-4 py-4 sm:px-6">
          <p class="text-[12px] text-ink-muted">
            ProductMend — CRO, SEO &amp; AI-search audits for e-commerce product pages.
          </p>
          <p class="text-[12px] text-ink-muted">Rust · Turso · SolidJS · Fireworks</p>
        </div>
      </footer>
    </div>
  );
}
