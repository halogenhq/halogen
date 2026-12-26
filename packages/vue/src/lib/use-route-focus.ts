import { router } from '@inertiajs/vue3';
import { announce } from '@ui-sdk/core';
import { nextTick, onBeforeUnmount, onMounted, toValue, watch, type MaybeRefOrGetter } from 'vue';

// A visit to another page, or back or forward through the history, moves the focus to the heading and announces the
// title, as a full page load would: the focus would otherwise stay on the link that was followed, or fall to the body
// when that link is gone. A visit that stays on its URL leaves the focus where it is.
export function useRouteFocus(
    heading: MaybeRefOrGetter<HTMLElement | null>,
    title: MaybeRefOrGetter<string>,
    hidden: MaybeRefOrGetter<boolean> = false,
) {
    let pending = false;

    // Inertia renders the new page before it fires `navigate`, so the title is the new page's by then.
    watch(
        () => toValue(hidden),
        (isHidden) => {
            if (isHidden || !pending) return;
            pending = false;
            toValue(heading)?.focus({ preventScroll: true });
        },
        { flush: 'post' },
    );

    let stop: (() => void) | undefined;
    onMounted(() => {
        stop = router.on('navigate', async (event) => {
            if (event.detail.type === 'initial') return;
            // The same event ends a slow visit, whose heading Vue shows once the flush ends.
            await nextTick();
            // A slow visit keeps the heading hidden until Inertia fires finish after navigate.
            pending = toValue(hidden);
            if (!pending) toValue(heading)?.focus({ preventScroll: true });
            announce(toValue(title));
        });
    });
    onBeforeUnmount(() => stop?.());
}
