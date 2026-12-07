import { http, router, type Page } from '@inertiajs/core';
import type { JsonValue, ResourceRecord } from './schema.gen';

// laravel-rust saves the whole session at the end of each request, so of two requests that overlap, the one that
// finishes last writes back the session it read: a save's flashed toast or errors are lost, or both responses carry
// them and they show twice. The panel keeps its requests apart both ways. A background request (a lazy prop, a poll, a
// field's options) waits until no write visit is in flight, and a save waits until no other request is, such as the
// badges that each page reloads as it lands, just as a save that another overtook sends itself again.
let writes = 0;
let requests = 0;
const listeners = new Set<() => void>();

function track(change: { writes?: number; requests?: number }) {
    writes += change.writes ?? 0;
    requests += change.requests ?? 0;
    listeners.forEach((listener) => listener());
}

// A visit starts as it is made, before its request goes out, and every visit that starts finishes, so the router's
// events count the visits. The `http` client's handlers count every request on the wire, the visits' a second time,
// which keeps the count above zero for exactly as long as one of them is in flight.
router.on('start', ({ detail: { visit } }) => track({ requests: 1, writes: visit.method !== 'get' ? 1 : 0 }));
router.on('finish', ({ detail: { visit } }) => track({ requests: -1, writes: visit.method !== 'get' ? -1 : 0 }));
http.onRequest((config) => {
    track({ requests: 1 });
    return config;
});
http.onResponse((response) => {
    track({ requests: -1 });
    return response;
});
http.onError(() => track({ requests: -1 }));

/** Whether a visit that writes (any method but GET) is in flight. */
export function isWriting(): boolean {
    return writes > 0;
}

/**
 * Whether any request through Inertia, a visit or a request of its `http` client, is in flight, or a write that
 * `afterRequests` let go is about to send its own.
 */
export function isRequesting(): boolean {
    return requests > 0;
}

/** Calls `listener` whenever a visit or a request starts or finishes, until the returned function unsubscribes it. */
export function subscribeToRequests(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

/** Resolves once no visit that writes is in flight: at once when none is, or when the last one finishes. */
export function afterWrites(): Promise<void> {
    if (!isWriting()) return Promise.resolve();
    return new Promise((resolve) => {
        const unsubscribe = subscribeToRequests(() => {
            if (isWriting()) return;
            unsubscribe();
            resolve();
        });
    });
}

/**
 * Resolves once no request is in flight, as a write waits for (see `isRequesting`): at once when none is. The writes
 * that wait go one at a time: the turn that it gives counts as a request in flight until the waiter's own request has
 * started, a task later, so that of the writes that waited for the same request, the next goes only once the one
 * before it has finished, and two writes that start together don't overlap either.
 */
export function afterRequests(): Promise<void> {
    return new Promise((resolve) => {
        const take = () => {
            if (isRequesting()) return false;
            track({ requests: 1 });
            setTimeout(() => track({ requests: -1 }));
            resolve();
            return true;
        };
        if (take()) return;
        const unsubscribe = subscribeToRequests(() => {
            if (take()) unsubscribe();
        });
    });
}

/**
 * The page of `records` with `patch`'s values over the attributes of the record whose `keyName` is `key`, as a write
 * shows the record before the server saved it: a cell that writes its value, or an optimistic action that writes what
 * its `optimistic` state says. The other records, and the page itself, are as they were.
 */
export function withRecordPatch<R extends { data: ResourceRecord[] }>(
    records: R,
    keyName: string,
    key: string,
    patch: Record<string, JsonValue>,
): R {
    return {
        ...records,
        data: records.data.map((record) => (String(record[keyName]) === key ? { ...record, ...patch } : record)),
    };
}

/**
 * Whether a write that landed back on the page failed, which a danger toast tells: an action halted, the session
 * expired, the record is gone or the server failed. The page keeps what the user entered.
 */
export function failed(page: Page): boolean {
    return page.flash?.toasts?.some((toast) => toast.status === 'danger') ?? false;
}
