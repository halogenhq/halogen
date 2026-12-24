import type { FormStore } from '@halogenhq/core';
import { untrack } from 'svelte';

// A form nested in another's as one store for the component's life. Core keeps a list's items by their place, so an item
// that moves reads the store of its new place, which `read` gives, and tells what follows it.
export function useNestedStore(read: () => FormStore): FormStore {
    const listeners = new Set<() => void>();
    $effect.pre(() => {
        read();
        untrack(() => listeners.forEach((listener) => listener()));
    });

    const subscribe: FormStore['subscribe'] = (listener) => {
        listeners.add(listener);
        const stop = read().subscribe(listener);
        return () => {
            listeners.delete(listener);
            stop();
        };
    };
    return new Proxy({} as FormStore, {
        get: (_, member) => (member === 'subscribe' ? subscribe : Reflect.get(read(), member)),
    });
}
