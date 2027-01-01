// @vitest-environment jsdom
import {
    config,
    http,
    HttpResponseError,
    router,
    type ActiveVisit,
    type HttpRequestConfig,
    type ReloadOptions,
    type VisitOptions,
} from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    afterVisits,
    afterWrites,
    errorMessage,
    fieldErrors,
    isConfirmationRequired,
    isUnauthenticated,
    isOutdated,
    isReturning,
    isVisiting,
    isWriting,
    requestJson,
    trackVisits,
    visitOptions,
    withRecordOrder,
    withRecordPatch,
    withRecordsPatch,
    yieldToWrites,
} from './writes';

beforeAll(() => {
    trackVisits();
});

// Inertia's reloads, deferred props and polls are async, as an optimistic write is.
function fire(name: 'start' | 'finish', method: string, async = false) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method, async } } }));
}

describe('isWriting', () => {
    it('holds while a visit that writes is in flight, and ignores reads', () => {
        expect(isWriting()).toBe(false);
        fire('start', 'get');
        expect(isWriting()).toBe(false);
        fire('start', 'patch');
        fire('start', 'post', true);
        fire('finish', 'patch');
        expect(isWriting()).toBe(true);
        fire('finish', 'post', true);
        fire('finish', 'get');
        expect(isWriting()).toBe(false);
    });
});

describe('isVisiting', () => {
    it("holds while a write or a visit to a page is in flight, and ignores the page's reloads", () => {
        fire('start', 'get', true);
        expect(isVisiting(), 'a reload').toBe(false);
        fire('start', 'get');
        expect(isVisiting(), 'a visit to a page').toBe(true);
        fire('finish', 'get');
        expect(isVisiting()).toBe(false);
        fire('start', 'patch', true);
        expect(isVisiting(), 'an optimistic write').toBe(true);
        fire('finish', 'patch', true);
        fire('finish', 'get', true);
        expect(isVisiting()).toBe(false);
    });
});

describe('afterWrites', () => {
    it('resolves at once without a write, and otherwise once the last write finishes', async () => {
        await expect(afterWrites()).resolves.toBeUndefined();
        fire('start', 'post');
        fire('start', 'put');
        let resolved = false;
        const waiting = afterWrites().then(() => (resolved = true));
        fire('finish', 'post');
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'put');
        await waiting;
        expect(resolved).toBe(true);
    });
});

// By the next task, the turn that `afterVisits` gave has ended unless its write started a visit.
function nextTask() {
    return new Promise((resolve) => setTimeout(resolve));
}

describe('afterVisits', () => {
    it("resolves at once beside the page's reloads, and otherwise once the last visit finishes", async () => {
        fire('start', 'get', true);
        await expect(afterVisits()).resolves.toBeUndefined();
        await nextTask();
        fire('start', 'get');
        let resolved = false;
        const waiting = afterVisits().then(() => (resolved = true));
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'get');
        await waiting;
        expect(resolved).toBe(true);
        fire('finish', 'get', true);
        await nextTask();
        expect(isVisiting()).toBe(false);
    });

    it('lets the writes that waited for the same visit go one at a time', async () => {
        fire('start', 'get');
        const sent: string[] = [];
        const write = (name: string) =>
            afterVisits().then(() => {
                sent.push(name);
                fire('start', 'patch');
            });
        const first = write('first');
        const second = write('second');
        fire('finish', 'get');
        await first;
        await nextTask();
        expect(sent, 'the second waits for the first to finish').toEqual(['first']);
        fire('finish', 'patch');
        await second;
        expect(sent).toEqual(['first', 'second']);
        fire('finish', 'patch');
        await nextTask();
        expect(isVisiting()).toBe(false);
    });

    it('keeps two writes that start together apart, and lets the next go when one sends nothing', async () => {
        const sent: string[] = [];
        const first = afterVisits().then(() => sent.push('first'));
        const second = afterVisits().then(() => {
            sent.push('second');
            fire('start', 'post');
        });
        await first;
        expect(sent).toEqual(['first']);
        await second;
        expect(sent, 'the first sent nothing, so the second goes a task later').toEqual(['first', 'second']);
        fire('finish', 'post');
        await nextTask();
        expect(isVisiting()).toBe(false);
    });
});

describe('yieldToWrites', () => {
    // As Inertia's router runs a reload's callbacks.
    function reload(options: ReloadOptions) {
        const cancel = vi.fn();
        const { onCancelToken, onFinish } = yieldToWrites(options);
        onCancelToken?.({ cancel });
        return { cancel, finish: () => onFinish?.({} as ActiveVisit) };
    }

    it('cancels a reload that a write overtakes, and lets one beside another page visit go on', () => {
        const onCancelToken = vi.fn();
        const { cancel, finish } = reload({ only: ['records'], onCancelToken });
        expect(onCancelToken).toHaveBeenCalledWith({ cancel });
        fire('start', 'get');
        fire('finish', 'get');
        expect(cancel).not.toHaveBeenCalled();
        fire('start', 'patch');
        expect(cancel).toHaveBeenCalled();
        finish();
        fire('finish', 'patch');
    });

    it('leaves a reload that has landed alone', () => {
        const onFinish = vi.fn();
        const { cancel, finish } = reload({ only: ['records'], onFinish });
        finish();
        expect(onFinish).toHaveBeenCalledOnce();
        fire('start', 'patch');
        expect(cancel).not.toHaveBeenCalled();
        fire('finish', 'patch');
    });
});

const popTo = (state: object | null) => window.dispatchEvent(new PopStateEvent('popstate', { state }));
const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
const address = `${window.location.pathname}${window.location.search}`;

function lands(url: string, page: object = {}) {
    const detail = { type: 'history', page: { url, component: 'Halogen/Resources/Index', props: {}, ...page } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail }));
}

describe('a page that the user comes back to', () => {
    const reload = vi.spyOn(router, 'reload');
    const back = async (page?: object) => {
        popTo({ page: {} });
        const wasOutdated = isOutdated();
        lands(address, page);
        await frame();
        return wasOutdated;
    };
    const write = () => {
        fire('start', 'patch');
        fire('finish', 'patch');
    };

    beforeEach(() => {
        trackVisits()();
        trackVisits();
        // A reset spy calls the router's own again.
        reload.mockReset().mockImplementation(() => {});
    });
    afterAll(() => reload.mockRestore());

    it('is as it was left until this tab writes, and then reads its props again', async () => {
        fire('start', 'get');
        fire('finish', 'get');
        expect(await back({ props: { records: {} } })).toBe(false);
        expect(reload).not.toHaveBeenCalled();
        write();
        expect(isOutdated(), 'the page that the write landed on is fresh').toBe(false);
        const page = {
            props: { records: { data: [{}], per_page: 1 }, tabCounts: null, lazyStates: {}, resource: {} },
            onceProps: { 'resource:posts:1': { prop: 'resource' } },
            scrollProps: { records: {} },
        };
        expect(await back(page)).toBe(true);
        const shown = ['records', 'tabCounts'];
        expect(reload).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ only: shown, reset: shown, preserveErrors: true, replace: true }),
        );
    });

    it('keeps the rows of a list that scrolled past its first page', async () => {
        write();
        await back({
            props: { records: { data: [{}, {}], per_page: 1 }, recordUrls: {}, tabCounts: {} },
            scrollProps: { records: {} },
        });
        expect(reload.mock.lastCall![0]!.only).toEqual(['tabCounts']);
    });

    it('reads a timeline again until it has scrolled past its first page', async () => {
        write();
        const view = (previousPage: string | null) => ({
            component: 'Halogen/Resources/View',
            props: { record: {}, activity: { data: [{}] } },
            scrollProps: { activity: { previousPage } },
        });
        await back(view(null));
        expect(reload.mock.lastCall![0]!.only).toEqual(['record', 'activity']);
        await back(view('newer'));
        expect(reload.mock.lastCall![0]!.only).toEqual(['record']);
    });

    it("leaves an edit page's record to its form", async () => {
        write();
        await back({ component: 'Halogen/Resources/Edit', props: { record: {}, fileUrls: {} } });
        expect(reload.mock.lastCall![0]!.only).toEqual(['fileUrls']);
        await back({ component: 'Halogen/Resources/View', props: { record: {} } });
        expect(reload.mock.lastCall![0]!.only).toEqual(['record']);
    });

    it('gives way to a visit of the user', async () => {
        write();
        await back();
        const cancel = vi.fn();
        reload.mock.lastCall![0]!.onCancelToken?.({ cancel });
        fire('start', 'get', true);
        expect(cancel).not.toHaveBeenCalled();
        fire('start', 'get');
        expect(cancel).toHaveBeenCalledOnce();
        fire('finish', 'get');
        fire('finish', 'get', true);
    });
});

describe('isReturning', () => {
    beforeEach(() => {
        trackVisits()();
        trackVisits();
    });

    it('holds from the way back to a page until its scroll is restored', async () => {
        expect(isReturning()).toBe(false);
        popTo({ page: {} });
        expect(isReturning()).toBe(true);
        lands(address);
        expect(isReturning(), 'the scroll is restored in the next frame').toBe(true);
        await frame();
        expect(isReturning()).toBe(false);
    });

    it('holds for the last of two quick steps back, whichever moment the first one lands at', async () => {
        popTo({ page: {} });
        lands(address);
        popTo({ page: {} });
        await frame();
        expect(isReturning(), "the first step's frame comes after the second step").toBe(true);
        lands('/admin/posts/7');
        await frame();
        expect(isReturning(), "the first step's page lands after the second step").toBe(true);
        lands(address);
        await frame();
        expect(isReturning()).toBe(false);
    });

    it('ignores a link to a place on the page', () => {
        popTo(null);
        expect(isReturning()).toBe(false);
    });
});

describe('trackVisits', () => {
    function visit(name: 'start' | 'finish', of: { method: string }) {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: of } }));
    }

    it('clears a visit that its stop cut off, and leaves the restarted count to the visits after it', async () => {
        const saving = { method: 'patch' };
        visit('start', saving);
        let resolved = false;
        const waiting = afterWrites().then(() => (resolved = true));
        trackVisits()();
        await waiting;
        expect(resolved, 'the stop lets the waiting write go').toBe(true);
        expect(isWriting()).toBe(false);

        trackVisits();
        const next = { method: 'post' };
        visit('start', next);
        visit('finish', saving);
        expect(isWriting(), 'the cut-off visit finishing leaves the next one counted').toBe(true);
        visit('finish', next);
        expect(isWriting()).toBe(false);
        expect(isVisiting()).toBe(false);
    });

    it('ignores an earlier stop once tracking restarted', () => {
        const stop = trackVisits();
        stop();
        const restarted = trackVisits();
        stop();
        expect(trackVisits(), 'the restarted tracking keeps running').toBe(restarted);
        const saving = { method: 'post' };
        visit('start', saving);
        expect(isWriting()).toBe(true);
        visit('finish', saving);
        expect(isWriting()).toBe(false);
    });
});

describe('visitOptions', () => {
    beforeAll(() => {
        sessionStorage.setItem('halogen:tab', '4-2');
        config.set('visitOptions', visitOptions);
    });
    afterAll(() => {
        sessionStorage.clear();
        config.set('visitOptions', undefined);
    });

    // The headers of the visit that `start` gives Inertia's router, which goes no further.
    const headersOf = (start: () => void) => {
        let headers: Record<string, string> = {};
        const stop = router.on('before', ({ detail: { visit } }) => {
            headers = visit.headers;
            return false;
        });
        start();
        stop();
        return headers;
    };
    const sent = (options: VisitOptions) => headersOf(() => router.visit('/admin/posts', options));
    const named = { 'X-Halogen-Tab': '4-2' };
    const saves = { ...named, 'X-Halogen-Save-Session': 'true' };

    it('saves the session with a write and with a visit that the user starts on the page', () => {
        expect(sent({ method: 'patch' })).toEqual(saves);
        expect(sent({ method: 'post', async: true }), 'an optimistic write').toEqual(saves);
        expect(sent({ only: ['records'] }), 'a filter').toEqual(saves);
        expect(sent({ except: ['navigation'] })).toEqual(saves);
        expect(sent({ only: ['records'], headers: { 'X-Tab': '2' } })).toEqual({ ...saves, 'X-Tab': '2' });
    });

    it('leaves the reloads that the page sends by itself, and a whole page as its prefetch', () => {
        expect(sent({ only: ['records'], async: true }), 'a poll').toEqual(named);
        expect(sent({}), 'a whole page').toEqual(named);
        expect(headersOf(() => router.prefetch('/admin/posts'))).toEqual({ ...named, Purpose: 'prefetch' });
    });

    it('names each tab apart, and a tab the same once its document reloads', async () => {
        const open = async () => {
            vi.resetModules();
            const { visitOptions: ofDocument } = await import('./writes');
            return ofDocument('/admin/posts', {}).headers?.['X-Halogen-Tab'];
        };
        sessionStorage.clear();
        const name = await open();
        expect(name).toBeTruthy();
        expect(await open()).toBe(name);
        sessionStorage.clear();
        expect(await open()).not.toBe(name);
    });
});

describe('withRecordPatch', () => {
    it('changes the one record whose key matches, and keeps the page', () => {
        const records = {
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'pending' },
            ],
            total: 2,
        };
        const changed = withRecordPatch(records, 'id', '2', { status: 'approved' });
        expect(changed).toEqual({
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'approved' },
            ],
            total: 2,
        });
        expect(changed.data[0]).toBe(records.data[0]);
        expect(records.data[1].status).toBe('pending');
    });
});

describe('withRecordsPatch', () => {
    it('changes every record whose key it takes, and keeps the others and the page', () => {
        const records = {
            data: [
                { id: 1, status: 'pending' },
                { id: 2, status: 'pending' },
                { id: 3, status: 'spam' },
            ],
            total: 3,
        };
        const selected = new Set(['1', '3']);
        const changed = withRecordsPatch(records, 'id', (key) => selected.has(key), { status: 'approved' });
        expect(changed).toEqual({
            data: [
                { id: 1, status: 'approved' },
                { id: 2, status: 'pending' },
                { id: 3, status: 'approved' },
            ],
            total: 3,
        });
        expect(changed.data[1]).toBe(records.data[1]);
        expect(records.data[0].status).toBe('pending');
    });
});

describe('withRecordOrder', () => {
    it('puts the records in the order of their keys, and keeps the page', () => {
        const records = {
            data: [
                { slug: 'news', name: 'News' },
                { slug: 'events', name: 'Events' },
                { slug: 'opinion', name: 'Opinion' },
            ],
            total: 3,
        };
        const ordered = withRecordOrder(records, 'slug', ['opinion', 'news', 'events']);
        expect(ordered.data.map((record) => record.slug)).toEqual(['opinion', 'news', 'events']);
        expect(ordered.total).toBe(3);
        expect(ordered.data[1]).toBe(records.data[0]);
        expect(records.data[0].slug).toBe('news');
    });

    it('keeps a record that the keys leave out after the others', () => {
        const records = { data: [{ id: 1 }, { id: 2 }, { id: 3 }] };
        expect(withRecordOrder(records, 'id', ['3', '1']).data).toEqual([{ id: 3 }, { id: 1 }, { id: 2 }]);
    });
});

describe('requestJson', () => {
    const answering = (data: string) => {
        const request = vi.fn(async (_config: HttpRequestConfig) => ({ status: 200, data, headers: {} }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request });
        return request;
    };

    afterEach(() => vi.restoreAllMocks());

    it('asks for JSON, sends its data as it is and reads the answer', async () => {
        const request = answering('{"token":"t-1"}');
        const data = new FormData();
        await expect(requestJson({ method: 'post', url: '/admin/uploads', data })).resolves.toEqual({ token: 't-1' });
        const [config] = request.mock.calls[0];
        expect(config.data).toBe(data);
        expect(config.headers).toEqual({ Accept: 'application/json' });
    });

    it('reads an empty answer as nothing', async () => {
        answering('');
        await expect(requestJson({ method: 'delete', url: '/admin/comments/undo/01J' })).resolves.toBeUndefined();
    });
});

describe('errorMessage and fieldErrors', () => {
    const failure = (status: number, body: unknown) =>
        new HttpResponseError('Failed', { status, data: JSON.stringify(body), headers: {} });

    it("read a refusal's message, from a failed request or the body that Precognition parsed", () => {
        expect(errorMessage(failure(403, { message: 'An editor publishes your posts.' }))).toBe(
            'An editor publishes your posts.',
        );
        expect(errorMessage({ message: 'Locked.' })).toBe('Locked.');
        expect(errorMessage(failure(500, 'oops'))).toBeUndefined();
        expect(errorMessage(new Error('offline'))).toBeUndefined();
    });

    it("leave a 401's message out, which isn't worded for the user", () => {
        const ended = failure(401, { message: 'Unauthenticated.' });
        expect(isUnauthenticated(ended)).toBe(true);
        expect(errorMessage(ended)).toBeUndefined();
        expect(isUnauthenticated(failure(403, { message: 'No.' }))).toBe(false);
        expect(isUnauthenticated(new Error('offline'))).toBe(false);
    });

    it("tell a confirmation that the user owes from the session's lock, which a wait frees", () => {
        expect(isConfirmationRequired(failure(423, { message: "Confirm it's you." }))).toBe(true);
        const locked = new HttpResponseError('423', { status: 423, data: '', headers: { 'retry-after': '1' } });
        expect(isConfirmationRequired(locked)).toBe(false);
        expect(isConfirmationRequired(failure(403, { message: 'No.' }))).toBe(false);
        expect(isConfirmationRequired(new Error('offline'))).toBe(false);
    });

    it("read the first message of each field of a 422's errors", () => {
        const invalid = failure(422, {
            message: 'The publish at field must be a valid date.',
            errors: { published_at: ['The publish at field must be a valid date.', 'Too soon.'] },
        });
        expect(fieldErrors(invalid)).toEqual({ published_at: 'The publish at field must be a valid date.' });
        expect(fieldErrors(failure(403, { message: 'No.' }))).toBeUndefined();
        expect(fieldErrors(failure(422, { message: 'Invalid.', errors: {} }))).toBeUndefined();
    });
});
