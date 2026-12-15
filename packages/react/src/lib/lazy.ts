import { lazy, type ComponentType } from 'react';

// The component that `load`'s module exports as `name`, loaded on first use. The `import()` stays at the call, where
// the bundler reads it.
export function lazyExport<M extends Record<K, ComponentType<any>>, K extends keyof M>(
    load: () => Promise<M>,
    name: K,
) {
    return lazy(() => load().then((module) => ({ default: module[name] })));
}
