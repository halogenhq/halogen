import { yieldToWrites } from '@halogenhq/core';
import type { ReloadOptions } from '@inertiajs/core';
import { usePoll } from '@inertiajs/vue3';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';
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
