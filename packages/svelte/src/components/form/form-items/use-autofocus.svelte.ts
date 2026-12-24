import { router } from '@inertiajs/svelte';

// On a full load, and after a visit to the page, which otherwise focuses the page's heading.
export function useAutofocus(name: () => string | undefined) {
    $effect(() => {
        const id = name();
        if (!id) return;
        const focus = () => document.getElementById(id)?.focus({ preventScroll: true });
        focus();
        return router.on('navigate', focus);
    });
}
