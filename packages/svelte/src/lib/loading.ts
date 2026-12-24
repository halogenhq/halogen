import { onMount } from 'svelte';

let loading = 0;
let loaded: (() => void)[] = [];

// Counts the component as loading while it is mounted, so that the page knows when everything it draws has loaded.
export function useLoading() {
    onMount(() => {
        loading += 1;
        return () => {
            loading -= 1;
            if (loading === 0) for (const resolve of loaded.splice(0)) resolve();
        };
    });
}

// Resolves once nothing counts as loading, or `undefined` when nothing does.
export function whenLoaded(): Promise<void> | undefined {
    return loading === 0 ? undefined : new Promise((resolve) => loaded.push(resolve));
}
