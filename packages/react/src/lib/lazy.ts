import { createElement, lazy, type ComponentType } from 'react';
import { onRetry, PartLoadError } from '@/lib/part-load-error';

type Part = { name: string; load: () => Promise<unknown> };

// The lazy components of the modules that have run, but those that `loadParts` has loaded.
const parts = new Set<Part>();
// On the server alone.
const drawn = new Set<string>();

// The component that `load`'s module exports as `name`, loaded on first use. The `import()` stays at the call, where
// the bundler reads it.
export function lazyExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(
    load: () => Promise<M>,
    name: K,
): M[K] {
    let loaded: M[K] | undefined;
    parts.add({ name: String(name), load: () => load().then((module) => (loaded = module[name])) });
    if (import.meta.env.SSR) {
        // `renderToString` gives a lazy component's place to its fallback rather than waiting for its code. One that
        // only the browser draws has no code here (`vite.ssr.config.ts`).
        const Part = (props: object) => {
            if (!loaded) return null;
            drawn.add(String(name));
            return createElement<object>(loaded, props);
        };
        return Part as unknown as M[K];
    }
    const start = () =>
        lazy(() =>
            loaded
                ? atOnce<{ default: M[K] }>({ default: loaded })
                : loadShown(load).then(
                      (module) => ({ default: module[name] }),
                      (cause: unknown) => {
                          onRetry(() => (Lazy = start()));
                          throw new PartLoadError(`${String(name)} failed to load`, { cause });
                      },
                  ),
        );
    let Lazy = start();
    return ((props: object) => createElement<object>(Lazy as unknown as ComponentType, props)) as unknown as M[K];
}

const LEAVING_MS = 10_000;

// WebKit cancels the imports of a page that the user leaves, which shows until the next one answers. Its part didn't
// fail, so it keeps waiting. A page that stays after all, as a download's does, tells of the failure late.
async function loadShown<M>(load: () => Promise<M>): Promise<M> {
    let isLeaving = false;
    const leave = () => (isLeaving = true);
    // Only while the code loads, as a page that listens to it for good may miss the browser's back cache.
    window.addEventListener('beforeunload', leave);
    try {
        return await load();
    } catch (error) {
        if (isLeaving) await new Promise((resolve) => setTimeout(resolve, LEAVING_MS));
        throw error;
    } finally {
        window.removeEventListener('beforeunload', leave);
    }
}

// A promise suspends the component once even when its code has loaded, so React reads this thenable as it draws it.
function atOnce<T>(value: T) {
    // oxlint-disable-next-line unicorn/no-thenable -- `lazy` takes a promise or another thenable
    return { then: (resolve: (value: T) => void) => resolve(value) } as unknown as Promise<T>;
}

// Loads the code of the lazy components that `isDrawn` picks by name, and of those that it brings.
export async function loadParts(isDrawn: (name: string) => boolean): Promise<void> {
    for (;;) {
        const next = [...parts].filter(({ name }) => isDrawn(name));
        if (next.length === 0) return;
        for (const part of next) parts.delete(part);
        await Promise.all(next.map(({ load }) => load()));
    }
}

// On the server: what `render` returns, and the names of the lazy components that it drew.
export function drawnBy<T>(render: () => T): [T, string[]] {
    drawn.clear();
    return [render(), [...drawn]];
}
