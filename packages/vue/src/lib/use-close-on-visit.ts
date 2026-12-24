import { isPageVisit } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// What lies over the page closes as a link's visit starts, so that the tap shows the page, and as a write lands on
// another page.
export function useCloseOnVisit(isOpen: MaybeRefOrGetter<boolean>, close: () => void) {
    watchPostEffect((onCleanup) => {
        if (!toValue(isOpen)) return;
        const stops = [
            router.on('before', ({ detail: { visit } }) => {
                if (isPageVisit(visit)) close();
            }),
            router.on('navigate', () => close()),
        ];
        onCleanup(() => stops.forEach((stop) => stop()));
    });
}
