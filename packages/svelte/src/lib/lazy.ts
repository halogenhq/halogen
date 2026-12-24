import { PartLoadError } from '@halogenhq/core';
import type { Component } from 'svelte';
import LazyPart from '@/components/lazy-part.svelte';

export type Part = {
    name: string;
    loaded?: Component<any>;
    // Loads the code, or joins the load on its way.
    start: () => Promise<Component<any>>;
};

// How a part tells the `Suspense` around it that its code is on its way, and by what it returns that it has come.
export const PARTS_LOADING = Symbol('halogen-parts-loading');

// The parts of the modules that have run, but those that `loadParts` has loaded.
const parts = new Set<Part>();
// On the server alone.
const drawn = new Set<string>();

// The component that `load`'s module exports by default, loaded on first use, under a `Suspense`. The `import()` stays
// at the call, where the bundler reads it. `name` is its component's, by which the server tells the browser what it
// drew.
export function lazyPart<C extends Component<any, any, any>>(load: () => Promise<{ default: C }>, name: string): C {
    let loading: Promise<Component<any>> | undefined;
    const part: Part = {
        name,
        start: () =>
            (loading ??= loadShown(load).then(
                (module) => (part.loaded = module.default),
                (cause: unknown) => {
                    loading = undefined;
                    throw new PartLoadError(`${name} failed to load`, { cause });
                },
            )),
    };
    parts.add(part);
    const lazy = (internals: any, props: object) => {
        if (import.meta.env.SSR && part.loaded) drawn.add(name);
        return (LazyPart as Component<any>)(internals, { part, props });
    };
    return lazy as unknown as C;
}

const LEAVING_MS = 10_000;

// WebKit cancels the imports of a page that the user leaves, which shows until the next one answers. Its part didn't
// fail, so it keeps waiting. A page that stays after all, as a download's does, tells of the failure late.
async function loadShown<M>(load: () => Promise<M>): Promise<M> {
    if (import.meta.env.SSR) return load();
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

// Loads the code of the parts that `isDrawn` picks by name, and of those that it brings.
export async function loadParts(isDrawn: (name: string) => boolean): Promise<void> {
    for (;;) {
        const next = [...parts].filter(({ name }) => isDrawn(name));
        if (next.length === 0) return;
        for (const part of next) parts.delete(part);
        await Promise.all(next.map((part) => part.start()));
    }
}

// On the server: what `render` returns, and the names of the parts that it drew.
export function drawnBy<T>(render: () => T): [T, string[]] {
    drawn.clear();
    return [render(), [...drawn]];
}
