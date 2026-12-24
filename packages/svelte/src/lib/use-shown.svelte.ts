import type { Current } from '@/lib/use-snapshot.svelte';

// Whether the element displays, as its container's width decides, which only the browser knows.
export function useShown(element: () => HTMLElement | null | undefined): Current<boolean> {
    let shown = $state(true);
    $effect(() => {
        const watched = element();
        const box = watched?.parentElement;
        if (!watched || !box) return;
        const observer = new ResizeObserver(() => (shown = getComputedStyle(watched).display !== 'none'));
        observer.observe(box);
        return () => observer.disconnect();
    });
    return {
        get current() {
            return shown;
        },
    };
}
