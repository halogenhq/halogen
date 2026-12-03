import type { Page } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';

// laravel-rust saves the whole session at the end of each request, so a request that runs alongside a save can write
// back the session it read before the save flashed its toast, and the toast is lost, or both responses carry it and it
// shows twice. A background reload (a lazy prop, a poll) therefore waits until no write visit is in flight.
let writes = 0;
const listeners = new Set<() => void>();

function track(change: number) {
    writes += change;
    listeners.forEach((listener) => listener());
}

router.on('start', ({ detail: { visit } }) => visit.method !== 'get' && track(1));
router.on('finish', ({ detail: { visit } }) => visit.method !== 'get' && track(-1));

/** Whether a visit that writes (any method but GET) is in flight. */
export function isWriting(): boolean {
    return writes > 0;
}

function subscribe(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Whether a visit that writes is in flight, re-rendering when that changes. */
export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribe, isWriting);
}

/**
 * Whether a write that landed back on the page failed, which a danger toast tells: an action halted, the session
 * expired, the record is gone or the server failed. The page keeps what the user entered.
 */
export function failed(page: Page): boolean {
    return page.flash?.toast?.status === 'danger';
}
