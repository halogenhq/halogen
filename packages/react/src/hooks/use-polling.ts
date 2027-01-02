import { hasLiveProp, isSocketLost, subscribeToSocket, yieldToWrites } from '@halogenhq/core';
import type { ReloadOptions } from '@inertiajs/core';
import { usePoll } from '@inertiajs/react';
import { useEffect, useSyncExternalStore } from 'react';
import { useLiveProps } from '@/lib/panel-context';
import { useIsWriting } from '@/lib/writes';

// Reloads the page's props that `options` names, `interval` milliseconds after the last reload ended, so that slow ones
// don't pile up. A write stops the polling, and the reload in flight with it (see `yieldToWrites`).
export function usePolling(interval: number, options: () => ReloadOptions, isPolling: boolean) {
    const writing = useIsWriting();
    const runs = isPolling && !writing;
    const { start, stop } = usePoll(interval, () => yieldToWrites(options()), { autoStart: runs, mode: 'rest' });
    useEffect(() => {
        if (runs) start();
        else stop();
    }, [runs, start, stop]);
}

// Whether the panel's socket reloads `props`, which then need no polling.
export function useIsLive(props: readonly string[]): boolean {
    const isLost = useSyncExternalStore(subscribeToSocket, isSocketLost, () => false);
    return hasLiveProp({ liveProps: useLiveProps() }, props) && !isLost;
}
