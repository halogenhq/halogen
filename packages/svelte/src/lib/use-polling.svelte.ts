import { hasLiveProp, isSocketLost, subscribeToSocket, yieldToWrites } from '@halogenhq/core';
import type { ReloadOptions } from '@inertiajs/core';
import { usePage, usePoll } from '@inertiajs/svelte';
import { untrack } from 'svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';
import { useIsWriting } from '@/lib/writes';

// Reloads the page's props that `options` names, `interval` milliseconds after the last reload ended, so that slow ones
// don't pile up. A write stops the polling, and the reload in flight with it (see `yieldToWrites`).
export function usePolling(interval: number, options: () => ReloadOptions, isPolling: () => boolean) {
    const writing = useIsWriting();
    const { start, stop } = usePoll(interval, () => yieldToWrites(options()), { autoStart: false, mode: 'rest' });
    const polls = $derived(isPolling() && !writing.current);
    $effect(() => {
        const change = polls ? start : stop;
        untrack(change);
    });
}

// Whether the panel's socket reloads the props, which then need no polling.
export function useIsLive(props: () => readonly string[]): Current<boolean> {
    const lost = useSnapshot({ subscribe: subscribeToSocket, getSnapshot: isSocketLost }, (isLost) => isLost);
    const page = usePage();
    const isLive = $derived(hasLiveProp(page, props()) && !lost.current);
    return {
        get current() {
            return isLive;
        },
    };
}
