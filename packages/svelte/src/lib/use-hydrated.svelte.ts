import { onMount } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// Once the first page has hydrated, in the browser alone.
let hydrated = false;

// `false` while the server renders the page and while the browser takes its markup over, whose first render has to draw
// the same, and `true` once the component has mounted. A component that mounts after the first page has hydrated starts
// from `true`.
export function useIsHydrated(): Current<boolean> {
    let isHydrated = $state(hydrated);
    onMount(() => {
        hydrated = true;
        isHydrated = true;
    });
    return {
        get current() {
            return isHydrated;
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
