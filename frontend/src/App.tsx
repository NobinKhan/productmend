import { createEffect, createMemo, createSignal, Show } from "solid-js";
import { Brand } from "./components/Brand";
import { Landing } from "./pages/Landing";
import { PublicReport } from "./pages/PublicReport";

/** Path-based routing for `/` and `/r/:token`. */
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
    <div class="flex min-h-dvh flex-col bg-paper-deep">
      <a
        href="#main"
        class="absolute left-4 top-4 z-50 -translate-y-24 border border-ink bg-paper px-3 py-2 font-mono text-[11px] font-bold uppercase tracking-[0.1em] transition-transform focus:translate-y-0"
      >
        Skip to content
      </a>

      <header class="border-b-2 border-ink bg-paper">
        <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-x-4 gap-y-2 px-4 py-2.5 sm:px-6">
          <a href="/" class="flex items-center gap-2.5" aria-label="ProductMend home">
            <Brand />
          </a>
          <div class="flex items-center gap-4">
            <span class="hidden font-mono text-[11px] uppercase tracking-[0.12em] text-ink-muted sm:inline">
              Form PM-100 · Rev 1
            </span>
            <nav aria-label="Primary">
              <a
                href="/"
                class="border border-ink px-2.5 py-1.5 font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-ink hover:bg-carbon"
              >
                New inspection
              </a>
            </nav>
          </div>
        </div>
      </header>

      <main id="main" class="mx-auto w-full max-w-6xl flex-1 px-4 py-6 sm:px-6 sm:py-8">
        <Show when={isLanding()}>
          <Landing />
        </Show>

        <Show when={publicToken()}>
          {(token) => <PublicReport token={token()} />}
        </Show>

        <Show when={!isLanding() && !publicToken()}>
          <div class="mx-auto max-w-md border border-rule-strong bg-paper px-6 py-10 text-center">
            <span class="stamp text-stamp-red">Not found</span>
            <h1 class="mt-4 font-display text-xl font-extrabold uppercase tracking-[-0.01em]">
              No such form
            </h1>
            <p class="mt-2 text-[13px] text-ink-secondary">
              This link does not point to a ProductMend page.
            </p>
            <a
              href="/"
              class="mt-4 inline-block border border-ink bg-ink px-4 py-2 font-mono text-[11px] font-bold uppercase tracking-[0.1em] text-paper hover:bg-blue-black"
            >
              Run an inspection
            </a>
          </div>
        </Show>
      </main>

      <footer class="border-t-2 border-ink bg-paper">
        <div class="mx-auto flex max-w-6xl flex-wrap items-baseline justify-between gap-x-4 gap-y-1 px-4 py-2.5 sm:px-6">
          <p class="font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">
            ProductMend · CRO, SEO &amp; AI-search inspection for product pages
          </p>
          <p class="font-mono text-[12px] uppercase tracking-[0.1em] text-ink-muted">
            Rust · Turso · SolidJS · Fireworks
          </p>
        </div>
      </footer>
    </div>
  );
}
