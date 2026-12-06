import { router, type Page } from '@inertiajs/core';

// laravel-rust saves the whole session at the end of each request, so a request that runs alongside a save can write
// back the session it read before the save flashed its toast or its errors, and they are lost, or both responses carry
// them and they show twice. A background request (a lazy prop, a poll, a field's options) therefore waits until no
// write visit is in flight.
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

/** Calls `listener` whenever a visit that writes starts or finishes, until the returned function unsubscribes it. */
export function subscribeToWrites(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Resolves once no visit that writes is in flight: at once when none is, or when the last one finishes. */
export function afterWrites(): Promise<void> {
    if (!isWriting()) return Promise.resolve();
    return new Promise((resolve) => {
        const unsubscribe = subscribeToWrites(() => {
            if (isWriting()) return;
            unsubscribe();
            resolve();
        });
    });
}

/**
 * Whether a write that landed back on the page failed, which a danger toast tells: an action halted, the session
 * expired, the record is gone or the server failed. The page keeps what the user entered.
 */
export function failed(page: Page): boolean {
    return page.flash?.toasts?.some((toast) => toast.status === 'danger') ?? false;
}
