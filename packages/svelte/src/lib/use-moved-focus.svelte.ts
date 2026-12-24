import { tick, untrack } from 'svelte';

// Svelte takes an element out and puts it back to move it, which drops the focus that it holds, so the control takes it
// back once `items` have their places.
export function useMovedFocus(root: () => HTMLElement | null | undefined, items: () => unknown) {
    $effect.pre(() => {
        items();
        const held = document.activeElement;
        if (!(held instanceof HTMLElement) || !untrack(root)?.contains(held)) return;
        void tick().then(() => {
            if (held.isConnected && document.activeElement === document.body) held.focus({ preventScroll: true });
        });
    });
}
