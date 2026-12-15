import { http, HttpResponseError, router, type HttpClient, type HttpRequestConfig, type Page } from '@inertiajs/core';
import type { ErrorResponse, Flash, ResourceRecord, ValidationErrorResponse } from './contract.gen';
import { isObject } from './json';

// laravel-rust saves the whole session at the end of each request. The panel's session lock runs one request of a
// session at a time, so that none writes back a session that another changed meanwhile, but a flashed toast or errors
// still go to whichever request of the session comes next, such as a poll that slipped in between a save and the page
// it leads to. The panel keeps its requests apart in the browser as well. A background request (a lazy prop, a poll, a
// field's options) waits until no write visit is in flight, and a save waits until no other request is, such as the
// badges that each page reloads as it lands, just as a save that another overtook sends itself again.
interface Counts {
    writes: number;
    requests: number;
}

let counts: Counts = { writes: 0, requests: 0 };
const listeners = new Set<() => void>();

// A response to a request sent before `trackRequests` stopped and started again can't take the new count below zero.
function track(of: Counts, change: { writes?: number; requests?: number }) {
    of.writes = Math.max(0, of.writes + (change.writes ?? 0));
    of.requests = Math.max(0, of.requests + (change.requests ?? 0));
    if (of === counts) listeners.forEach((listener) => listener());
}

let stopTracking: (() => void) | undefined;
const stoppedVisits = new WeakSet<object>();

// A visit starts as it is made, before its request goes out, and every visit that starts finishes, so the router's
// events count the visits. The `http` client's handlers count every request on the wire, the visits' a second time,
// which keeps the count above zero for exactly as long as one of them is in flight. The renderer starts counting before
// its app, and a second call returns the first one's stop. The stop clears what is in flight, and Inertia hands a
// visit's `start` and `finish` the same object, so a visit that the stop cut off doesn't count once it finishes.
export function trackRequests(): () => void {
    if (stopTracking) return stopTracking;
    const session = counts;
    const visits = new Set<object>();
    const stops = [
        router.on('start', ({ detail: { visit } }) => {
            visits.add(visit);
            track(session, { requests: 1, writes: visit.method !== 'get' ? 1 : 0 });
        }),
        router.on('finish', ({ detail: { visit } }) => {
            visits.delete(visit);
            if (stoppedVisits.delete(visit)) return;
            track(session, { requests: -1, writes: visit.method !== 'get' ? -1 : 0 });
        }),
        http.onRequest((config) => {
            track(session, { requests: 1 });
            return config;
        }),
        http.onResponse((response) => {
            track(session, { requests: -1 });
            return response;
        }),
        http.onError(() => track(session, { requests: -1 })),
    ];
    const stop = () => {
        if (stopTracking !== stop) return;
        stops.forEach((each) => each());
        visits.forEach((visit) => stoppedVisits.add(visit));
        stopTracking = undefined;
        counts = { writes: 0, requests: 0 };
        listeners.forEach((listener) => listener());
    };
    stopTracking = stop;
    return stop;
}

// A `423 Locked` with `Retry-After` means the request waited longer than the panel lets it for another request of its
// session, which held the session's lock. A `423` without the header, such as a password confirmation's, fails as it is.
export function retryingLockedSession(client: HttpClient): HttpClient {
    return {
        async request(config) {
            try {
                return await client.request(config);
            } catch (error) {
                const retryAfter =
                    error instanceof HttpResponseError && error.response.status === 423
                        ? Number.parseInt(error.response.headers['retry-after'] ?? '', 10)
                        : Number.NaN;
                if (!(retryAfter >= 0) || config.signal?.aborted) throw error;
                await new Promise((resolve) => setTimeout(resolve, retryAfter * 1000));
                return client.request(config);
            }
        },
    };
}

export function isWriting(): boolean {
    return counts.writes > 0;
}

// A write that `afterRequests` let go counts until it has sent its own request.
export function isRequesting(): boolean {
    return counts.requests > 0;
}

export function subscribeToRequests(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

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

// The writes that wait go one at a time: the turn that it gives counts as a request in flight until the waiter's own
// request has started, a task later, so two writes that waited for the same request, or start together, don't overlap.
export function afterRequests(): Promise<void> {
    return new Promise((resolve) => {
        const take = () => {
            if (isRequesting()) return false;
            const turn = counts;
            track(turn, { requests: 1 });
            setTimeout(() => track(turn, { requests: -1 }));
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
 * Sends `config` through Inertia's client, which sends the XSRF token and runs the app's request handlers, asking for
 * JSON, and reads the answer's JSON, or `undefined` for an empty answer. Inertia's client sends a plain object as JSON
 * and a `FormData` as it is. A `background` request, such as a lazy read or an upload, starts once no write visit is in
 * flight, which it would race for the session, unless its `signal` aborted meanwhile. A failed request rejects as
 * Inertia's client does, with an `HttpResponseError` whose body `errorMessage` and `fieldErrors` read.
 */
export async function requestJson<T>(config: HttpRequestConfig, { background = false } = {}): Promise<T> {
    if (background) {
        await afterWrites();
        config.signal?.throwIfAborted();
    }
    const response = await http.getClient().request({
        ...config,
        headers: { Accept: 'application/json', ...config.headers },
    });
    return (response.data === '' ? undefined : JSON.parse(response.data)) as T;
}

// The JSON body of an error answer: a failed request's text, or the body that Precognition parsed already.
function errorBody(failure: unknown): unknown {
    const data = failure instanceof HttpResponseError ? failure.response.data : failure;
    if (typeof data !== 'string') return data instanceof Error ? undefined : data;
    try {
        return JSON.parse(data) as unknown;
    } catch {
        return undefined;
    }
}

/** The `message` of an error answer's `ErrorResponse` or `ValidationErrorResponse`, such as a policy's refusal. */
export function errorMessage(failure: unknown): string | undefined {
    const body = errorBody(failure);
    if (!isObject(body)) return undefined;
    const { message } = body as Partial<ErrorResponse>;
    return typeof message === 'string' && message !== '' ? message : undefined;
}

/** The first message of each field of a `422`'s `ValidationErrorResponse`, by the field's path. */
export function fieldErrors(failure: unknown): Record<string, string> | undefined {
    if (!(failure instanceof HttpResponseError) || failure.response.status !== 422) return undefined;
    const body = errorBody(failure);
    const errors = isObject(body) ? (body as Partial<ValidationErrorResponse>).errors : undefined;
    if (!isObject(errors)) return undefined;
    const first = Object.entries(errors).flatMap(([field, messages]) =>
        Array.isArray(messages) && typeof messages[0] === 'string' ? [[field, messages[0]] as const] : [],
    );
    return first.length > 0 ? Object.fromEntries(first) : undefined;
}

// A cell that writes its value, or an optimistic action, shows the record before the server saved it.
export function withRecordPatch<R extends { data: ResourceRecord[] }>(
    records: R,
    keyName: string,
    key: string,
    patch: Record<string, unknown>,
): R {
    return withRecordsPatch(records, keyName, (each) => each === key, patch);
}

// A bulk action that writes the same values on every selected record shows them before the server answers.
export function withRecordsPatch<R extends { data: ResourceRecord[] }>(
    records: R,
    keyName: string,
    patched: (key: string) => boolean,
    patch: Record<string, unknown>,
): R {
    return {
        ...records,
        data: records.data.map((record) => (patched(String(record[keyName])) ? { ...record, ...patch } : record)),
    };
}

// A record that `keys` leaves out goes after the ones it names.
export function withRecordOrder<R extends { data: ResourceRecord[] }>(records: R, keyName: string, keys: string[]): R {
    const place = new Map(keys.map((key, index) => [key, index]));
    const at = (record: ResourceRecord) => place.get(String(record[keyName])) ?? keys.length;
    return { ...records, data: [...records.data].sort((a, b) => at(a) - at(b)) };
}

// A write that lands back on the page failed when a danger toast tells so: an action halted, the session expired, the
// record is gone or the server failed. The page keeps what the user entered.
export function failed(page: Page): boolean {
    return (page.flash as Flash | undefined)?.toasts?.some((toast) => toast.status === 'danger') ?? false;
}
