import {
    http,
    HttpResponseError,
    router,
    type HttpRequestConfig,
    type Page,
    type PendingVisit,
    type ReloadOptions,
    type RequestPayload,
    type VisitOptions,
    type PageProps,
} from '@inertiajs/core';
import type { ErrorResponse, Flash, RecordVersion, ResourceRecord, ValidationErrorResponse } from './contract.gen';
import { keepIconNodes } from './icon-nodes';
import { isObject } from './json';
import { RECORD_PROPS } from './record-props';

// The panel's reloads go out side by side, as the server saves the session for the user's own visits alone
// (`visitOptions`). Only the visits keep an order. Inertia interrupts a visit when the next one starts, unless they are
// async, and a session that the browser's cookie holds has no lock on the server, where two writes at once would lose
// what one of them changed. So a write waits for the write, or for the visit to another page, in flight
// (`afterVisits`). And what the server reads for the page's props during a write may be from before it, so their
// reloads wait for the writes (`afterWrites`) or yield to them (`yieldToWrites`).
interface Counts {
    writes: number;
    visits: number;
}

let counts: Counts = { writes: 0, visits: 0 };
const listeners = new Set<() => void>();
let returning = false;
let written = false;

// A visit that started before `trackVisits` stopped and started again can't take the new count below zero.
function track(of: Counts, change: Counts) {
    of.writes = Math.max(0, of.writes + change.writes);
    of.visits = Math.max(0, of.visits + change.visits);
    if (of === counts) listeners.forEach((listener) => listener());
}

function trackVisit(of: Counts, { method, async }: PendingVisit, change: 1 | -1) {
    const writes = method !== 'get';
    if (writes || !async) track(of, { writes: writes ? change : 0, visits: change });
}

const STORAGE = 'halogen:tab';
let tab: string | undefined;

// The server answers a write on the page that it leads to, and the name tells it which tab asked. It goes with every
// visit, as Inertia matches a click with its prefetch by their headers.
function tabName(): string {
    if (tab) return tab;
    tab = crypto.getRandomValues(new Uint32Array(2)).join('-');
    try {
        tab = sessionStorage.getItem(STORAGE) ?? tab;
        sessionStorage.setItem(STORAGE, tab);
    } catch {
        // A document that reloads then takes another name.
    }
    return tab;
}

// Inertia's `visitOptions` default, which the renderer gives its app. A write and a visit that the user starts on the
// page, such as a filter's, save the session: they extend it and take its toasts. A reload that the page sends by itself
// is async, and an idle page's session ends on time. The server saves it for a whole page without the header, which
// would keep a click from the page that Inertia prefetched for it. The browser sends the headers again with the page
// that a write redirects to.
/** @internal */
export function visitOptions(_href: string, options: VisitOptions): VisitOptions {
    const { method = 'get', async, only, except, reset, headers } = options;
    const isPartial = [only, except, reset].some((props) => props?.length);
    const named = { ...headers, 'X-Halogen-Tab': tabName() };
    if (method === 'get' && (async || !isPartial)) return { headers: named };
    return { headers: { ...named, 'X-Halogen-Save-Session': 'true' } };
}

let stopTracking: (() => void) | undefined;
const stoppedVisits = new WeakSet<object>();

// A visit starts as it is made, before its request goes out, and every visit that starts finishes, so the router's
// events count the visits. The renderer starts counting before its app, and a second call returns the first one's stop.
// The stop clears what is in flight, and Inertia hands a visit's `start` and `finish` the same object, so a visit that
// the stop cut off doesn't count once it finishes.
/** @internal */
export function trackVisits(): () => void {
    if (stopTracking) return stopTracking;
    const session = counts;
    const visits = new Set<object>();
    const stops = [
        router.on('start', ({ detail: { visit } }) => {
            if (visit.method !== 'get') written = true;
            visits.add(visit);
            trackVisit(session, visit, 1);
        }),
        router.on('finish', ({ detail: { visit } }) => {
            visits.delete(visit);
            if (!stoppedVisits.delete(visit)) trackVisit(session, visit, -1);
        }),
        followReturns(),
    ];
    const stop = () => {
        if (stopTracking !== stop) return;
        stops.forEach((each) => each());
        visits.forEach((visit) => stoppedVisits.add(visit));
        stopTracking = undefined;
        written = false;
        counts = { writes: 0, visits: 0 };
        listeners.forEach((listener) => listener());
    };
    stopTracking = stop;
    return stop;
}

// A link to a place on this page brings no state, and leaves the page as it is. Inertia restores the scroll in the frame
// after it draws the page that the user came back to.
function followReturns(): () => void {
    if (typeof window === 'undefined') return () => {};
    let frame = 0;
    const onPopState = (event: PopStateEvent) => {
        cancelAnimationFrame(frame);
        returning = event.state !== null;
    };
    window.addEventListener('popstate', onPopState);
    const stop = router.on('navigate', ({ detail: { page } }) => {
        // The page of an earlier step back may land after the user went on to another.
        const { pathname, search } = new URL(page.url, window.location.href);
        if (!returning || pathname !== window.location.pathname || search !== window.location.search) return;
        frame = requestAnimationFrame(() => (returning = false));
        if (written) refresh(page);
    });
    return () => {
        cancelAnimationFrame(frame);
        returning = false;
        window.removeEventListener('popstate', onPopState);
        stop();
    };
}

// Whether the page that draws is one that the user came back to, whose scroll Inertia is about to restore: what the page
// draws later than that comes too late for it.
/** @internal */
export function isReturning(): boolean {
    return returning;
}

// Whether that page may show values from before a write of this tab, as the history keeps a page as it was left.
/** @internal */
export function isOutdated(): boolean {
    return returning && written;
}

// A write that goes out as JSON rather than as a visit, such as one that the assistant makes.
/** @internal */
export function noteWrite(): void {
    written = true;
}

// Reads again what the page shows, which Inertia drew from the history without a request. It names the props that the
// page has loaded, as the others load once they show. These stay as they are:
//
// - The schemas, which the server sends once.
// - An edit page's record, which its form merges (`createLiveRecord`).
// - The values of lazy columns, which the list asks for by their records.
// - What scrolled past its first page, as the reload brings one page and would lose the user's place. A list tells by its
//   rows, since the reload of a single row clears its cursors.
//
// A page that the server leads to instead, as from the login page once the user is in, takes this one's place in the
// history, so that the next step back goes on.
function refresh({ component, props, onceProps = {}, scrollProps = {} }: Page) {
    const kept = new Set(['lazyStates', ...Object.values(onceProps).map(({ prop }) => String(prop))]);
    if (component === 'Halogen/Resources/Edit') kept.add('record');
    for (const [prop, { previousPage }] of Object.entries(scrollProps)) {
        const { data = [], per_page } = (props[prop] ?? {}) as { data?: unknown[]; per_page?: number };
        const hasScrolled = per_page === undefined ? previousPage !== null : data.length > per_page;
        if (hasScrolled) for (const name of prop === 'records' ? RECORD_PROPS : [prop]) kept.add(name);
    }
    const shown = Object.keys(props).filter((prop) => !kept.has(prop));
    router.reload(yieldTo(isVisiting, { only: shown, reset: shown, preserveErrors: true, replace: true }));
}

export function isWriting(): boolean {
    return counts.writes > 0;
}

// Whether a visit that writes or that moves the page is in flight, or a write that `afterVisits` let go is about to
// start. A reload of the page's props is neither.
export function isVisiting(): boolean {
    return counts.visits > 0;
}

export function subscribeToVisits(listener: () => void): () => void {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

export function afterWrites(): Promise<void> {
    if (!isWriting()) return Promise.resolve();
    return new Promise((resolve) => {
        const unsubscribe = subscribeToVisits(() => {
            if (isWriting()) return;
            unsubscribe();
            resolve();
        });
    });
}

// The writes that wait go one at a time: the turn that it gives counts as a visit in flight until the waiter's own
// visit has started, a task later, so two writes that waited for the same visit, or start together, don't overlap.
export function afterVisits(): Promise<void> {
    return new Promise((resolve) => {
        const take = () => {
            if (isVisiting()) return false;
            const turn = counts;
            track(turn, { writes: 0, visits: 1 });
            setTimeout(() => track(turn, { writes: 0, visits: -1 }));
            resolve();
            return true;
        };
        if (take()) return;
        const unsubscribe = subscribeToVisits(() => {
            if (take()) unsubscribe();
        });
    });
}

// The `options` of a reload of the page's props that its caller asks for again after a write, such as a poll: a write
// that starts cancels it, as its answer could land after the write's page with what the server read before the write.
export function yieldToWrites(options: ReloadOptions): ReloadOptions {
    return yieldTo(isWriting, options);
}

function yieldTo(isBusy: () => boolean, options: ReloadOptions): ReloadOptions {
    let unsubscribe = () => {};
    return {
        ...options,
        onCancelToken: (token) => {
            unsubscribe = subscribeToVisits(() => {
                if (isBusy()) token.cancel();
            });
            options.onCancelToken?.(token);
        },
        onFinish: (visit) => {
            unsubscribe();
            return options.onFinish?.(visit);
        },
    };
}

// Sends `config` through Inertia's client, which sends the XSRF token and runs the app's request handlers, asking for
// JSON, and reads the answer's JSON, or `undefined` for an empty answer. Inertia's client sends a plain object as JSON
// and a `FormData` as it is. A failed request rejects as Inertia's client does, with an `HttpResponseError` whose body
// `errorMessage` and `fieldErrors` read.
export async function requestJson<T>(config: HttpRequestConfig): Promise<T> {
    const response = await http.getClient().request({
        ...config,
        headers: { Accept: 'application/json', ...config.headers },
    });
    const answer: unknown = response.data === '' ? undefined : JSON.parse(response.data);
    keepIconNodes(answer);
    return answer as T;
}

// Whether the session has ended, which `endSession` answers.
export function isUnauthenticated(failure: unknown): boolean {
    return failure instanceof HttpResponseError && failure.response.status === 401;
}

// Whether the `403` is for a missing or stale CSRF token, which refuses nobody.
export function isTokenMismatch(failure: unknown): boolean {
    return failure instanceof HttpResponseError && failure.response.headers['x-csrf-error'] === 'token-mismatch';
}

// Whether the request waits for the user to confirm it's them, on the panel's confirm page, which returns to the page
// that sent it. The session's lock answers 423 too, with `Retry-After`.
export function isConfirmationRequired(failure: unknown): boolean {
    return (
        failure instanceof HttpResponseError &&
        failure.response.status === 423 &&
        !failure.response.headers['retry-after']
    );
}

let confirming = false;

// Asks for what `requestJson` was refused with `isConfirmationRequired` as a visit, which the server leads to the
// confirm page: the page knows no address of it.
export function visitConfirmation(url: string, data: RequestPayload): void {
    confirming = true;
    try {
        router.post(url, data);
    } finally {
        confirming = false;
    }
}

// Whether the visit that is about to start leaves the page for the confirm page, though it writes.
/** @internal */
export function isVisitingConfirmation(): boolean {
    return confirming;
}

// The JSON body of an error answer: a failed request's text, or the body that Precognition parsed already.
export function errorBody(failure: unknown): unknown {
    const data = failure instanceof HttpResponseError ? failure.response.data : failure;
    if (typeof data !== 'string') return data instanceof Error ? undefined : data;
    try {
        return JSON.parse(data) as unknown;
    } catch {
        return undefined;
    }
}

// The `message` of an error answer's `ErrorResponse` or `ValidationErrorResponse`, such as a policy's refusal. A `401`'s
// is the framework's own, which isn't worded for the user.
export function errorMessage(failure: unknown): string | undefined {
    if (isUnauthenticated(failure)) return undefined;
    const body = errorBody(failure);
    if (!isObject(body)) return undefined;
    const { message } = body as Partial<ErrorResponse>;
    return typeof message === 'string' && message !== '' ? message : undefined;
}

// The first message of each field of a `422`'s `ValidationErrorResponse`, by the field's path.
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
/** @internal */
export function withRecordOrder<R extends { data: ResourceRecord[] }>(records: R, keyName: string, keys: string[]): R {
    const place = new Map(keys.map((key, index) => [key, index]));
    const at = (record: ResourceRecord) => place.get(String(record[keyName])) ?? keys.length;
    return { ...records, data: [...records.data].sort((a, b) => at(a) - at(b)) };
}

// A write that lands back on the page failed when a danger toast tells so: an action halted, the session expired, the
// record is gone or the server failed. The page keeps what the user entered.
/** @internal */
export function failed(page: Page): boolean {
    return (page.flash as Flash | undefined)?.toasts?.some((toast) => toast.status === 'danger') ?? false;
}

// Names the version of the record at a write's URL, or none for a resource that checks no versions.
export function ifMatch(version: RecordVersion | undefined): Record<string, string> {
    return version === undefined ? {} : { 'If-Match': version };
}

/** @internal */
export type RecordWrite = {
    method: 'patch' | 'post';
    url: string;
    // That of the record at `url`, read as `data` is.
    version?: () => RecordVersion | undefined;
    // Read as the write starts, once the visits before it end.
    data: () => Record<string, string | string[] | number | null>;
    // The page's props with the write made, which go back when the server refuses it.
    optimistic: (props: PageProps) => Partial<PageProps>;
    // Takes the page that the server answers with before it shows, with its toasts.
    onAnswer?: (page: Page) => void;
};
