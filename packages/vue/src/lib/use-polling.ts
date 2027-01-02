import { hasLiveProp, isSocketLost, subscribeToSocket, yieldToWrites } from '@halogenhq/core';
import type { ReloadOptions } from '@inertiajs/core';
import { usePage, usePoll } from '@inertiajs/vue3';
import { computed, toValue, watchPostEffect, type ComputedRef, type MaybeRefOrGetter } from 'vue';
import { useSnapshot } from '@/lib/use-snapshot';
import { useIsWriting } from '@/lib/writes';

// Reloads the page's props that `options` names, `interval` milliseconds after the last reload ended, so that slow ones
// don't pile up. A write stops the polling, and the reload in flight with it (see `yieldToWrites`).
export function usePolling(interval: number, options: () => ReloadOptions, isPolling: MaybeRefOrGetter<boolean>) {
    const writing = useIsWriting();
    const { start, stop } = usePoll(interval, () => yieldToWrites(options()), { autoStart: false, mode: 'rest' });
    watchPostEffect(() => {
        if (toValue(isPolling) && !writing.value) start();
        else stop();
    });
}

const socket = { subscribe: subscribeToSocket, getSnapshot: isSocketLost };

// Whether the panel's socket reloads `props`, which then need no polling.
export function useIsLive(props: readonly string[]): ComputedRef<boolean> {
    const isLost = useSnapshot(socket, (lost) => lost);
    const page = usePage();
    return computed(() => hasLiveProp(page, props) && !isLost.value);
}
