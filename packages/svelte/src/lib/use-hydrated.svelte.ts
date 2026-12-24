import { onMount } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// Whether a component that mounts may draw what the browser knows: once the first page has hydrated, or from the start
// where the server rendered none.
let hydrated = typeof document !== 'undefined' && !document.querySelector('[data-server-rendered]');

export const isHydrated = () => hydrated;

export function markHydrated() {
    hydrated = true;
}

// `false` while the server renders the page and while the browser takes its markup over, whose first render has to draw
// the same, and `true` once the component has mounted. A component that mounts after the first page has hydrated starts
// from `true`.
export function useIsHydrated(): Current<boolean> {
    let current = $state(hydrated);
    onMount(() => {
        hydrated = true;
        current = true;
    });
    return {
        get current() {
            return current;
        },
    };
}

// The state that the browser keeps, as `$state(read())`. A page that the server rendered starts from `rendered`, which
// the server knows, and takes the browser's once it has hydrated.
export function useBrowserState<T>(rendered: () => T, read: () => T): { current: T } {
    let state = $state.raw(hydrated ? read() : rendered());
    if (!hydrated) {
        onMount(() => {
            hydrated = true;
            state = read();
        });
    }
    return {
        get current() {
            return state;
        },
        set current(next) {
            state = next;
        },
    };
}
