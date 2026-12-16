import { createElement, lazy, type ComponentType, type LazyExoticComponent } from 'react';

// On the server alone: what loads the code of each lazy component of the modules that have run.
const loads: (() => Promise<unknown>)[] = [];

// The component that `load`'s module exports as `name`, loaded on first use. The `import()` stays at the call, where
// the bundler reads it.
export function lazyExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(
    load: () => Promise<M>,
    name: K,
) {
    if (import.meta.env.SSR) return loadedExport(load, name);
    return lazy(() => load().then((module) => ({ default: module[name] })));
}

// `renderToString` gives a lazy component's place to its fallback rather than waiting for its code, so the server loads
// the code of all of them as it starts (`loadLazyExports`). One that only the browser draws has none there.
function loadedExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(load: () => Promise<M>, name: K) {
    let loaded: ComponentType<any> | undefined;
    loads.push(() => load().then((module) => (loaded = module[name])));
    const Loaded = (props: object) => (loaded ? createElement(loaded, props) : null);
    return Loaded as unknown as LazyExoticComponent<M[K]>;
}

// A component's code may bring lazy components of its own.
export async function loadLazyExports(): Promise<void> {
    while (loads.length > 0) await Promise.all(loads.splice(0).map((load) => load()));
}
