import { router } from '@inertiajs/svelte';
import { announce } from '@ui-sdk/core';
import { onMount, tick } from 'svelte';

// A visit to another page, or back or forward through the history, moves the focus to the heading and announces the
// title, as a full page load would: the focus would otherwise stay on the link that was followed, or fall to the body
// when that link is gone. A visit that stays on its URL leaves the focus where it is.
export function useRouteFocus(
    heading: () => HTMLElement | null | undefined,
    title: () => string,
    hidden: () => boolean = () => false,
) {
    let pending = false;

    $effect(() => {
        if (hidden() || !pending) return;
        pending = false;
        heading()?.focus({ preventScroll: true });
    });

    onMount(() =>
        router.on('navigate', (event) => {
            if (event.detail.type === 'initial') return;
            // Inertia sets the new page before it fires `navigate`, which Svelte draws once the flush ends.
            void tick().then(() => {
                // A slow visit keeps the heading hidden until Inertia fires finish after navigate.
                pending = hidden();
                if (!pending) heading()?.focus({ preventScroll: true });
                announce(title());
            });
        }),
    );
}
