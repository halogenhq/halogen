import { router } from '@inertiajs/vue3';
import { watchPostEffect } from 'vue';

// On a full load, and after a visit to the page, which otherwise focuses the page's heading.
export function useAutofocus(name: () => string | undefined) {
    watchPostEffect((onCleanup) => {
        const id = name();
        if (!id) return;
        const focus = () => document.getElementById(id)?.focus({ preventScroll: true });
        focus();
        onCleanup(router.on('navigate', focus));
    });
}
