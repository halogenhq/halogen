// @vitest-environment jsdom
import { http, HttpNetworkError, HttpResponseError, type HttpRequestConfig, type HttpResponse } from '@inertiajs/core';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import {
    afterRequests,
    afterWrites,
    errorMessage,
    fieldErrors,
    isRequesting,
    isWriting,
    requestJson,
    retryingLockedSession,
    trackRequests,
    withRecordOrder,
    withRecordPatch,
    withRecordsPatch,
} from './writes';

beforeAll(() => {
    trackRequests();
});

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

describe('isWriting', () => {
    it('holds while a visit that writes is in flight, and ignores reads', () => {
        expect(isWriting()).toBe(false);
        fire('start', 'get');
        expect(isWriting()).toBe(false);
        fire('start', 'patch');
        fire('start', 'post');
        fire('finish', 'patch');
        expect(isWriting()).toBe(true);
        fire('finish', 'post');
        fire('finish', 'get');
        expect(isWriting()).toBe(false);
    });
});

describe('isRequesting', () => {
    it('holds while any visit or request of the http client is in flight', async () => {
        expect(isRequesting()).toBe(false);
        fire('start', 'get');
        expect(isRequesting(), 'a visit counts as it starts, before its request goes out').toBe(true);
        await http.processRequest({ method: 'get', url: '/admin' });
        fire('finish', 'get');
        expect(isRequesting(), 'its request still runs').toBe(true);
        await http.processResponse({ status: 200, data: '{}', headers: {} });
        expect(isRequesting()).toBe(false);
        await http.processRequest({ method: 'post', url: '/admin/posts/form-state' });
        expect(isRequesting()).toBe(true);
        await http.processError(new HttpNetworkError('Network error', '/admin/posts/form-state'));
        expect(isRequesting()).toBe(false);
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

// By the next task, the turn that `afterRequests` gave has ended unless its write started a request.
function nextTask() {
    return new Promise((resolve) => setTimeout(resolve));
}

describe('afterRequests', () => {
    it('resolves at once without a request, and otherwise once the last request finishes', async () => {
        await expect(afterRequests()).resolves.toBeUndefined();
        await nextTask();
        fire('start', 'get');
        let resolved = false;
        const waiting = afterRequests().then(() => (resolved = true));
        await Promise.resolve();
        expect(resolved).toBe(false);
        fire('finish', 'get');
        await waiting;
        expect(resolved).toBe(true);
        await nextTask();
        expect(isRequesting()).toBe(false);
    });

    it('lets the writes that waited for the same request go one at a time', async () => {
        fire('start', 'get');
        const sent: string[] = [];
        const write = (name: string) =>
            afterRequests().then(() => {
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
        expect(isRequesting()).toBe(false);
    });

    it('keeps two writes that start together apart, and lets the next go when one sends nothing', async () => {
        const sent: string[] = [];
        const first = afterRequests().then(() => sent.push('first'));
        const second = afterRequests().then(() => {
            sent.push('second');
            fire('start', 'post');
        });
        await first;
        expect(sent).toEqual(['first']);
        await second;
        expect(sent, 'the first sent nothing, so the second goes a task later').toEqual(['first', 'second']);
        fire('finish', 'post');
        await nextTask();
        expect(isRequesting()).toBe(false);
    });
});

describe('trackRequests', () => {
    function visit(name: 'start' | 'finish', of: { method: string }) {
        document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: of } }));
    }

    it('clears a visit that its stop cut off, and leaves the restarted count to the visits after it', async () => {
        const saving = { method: 'patch' };
        visit('start', saving);
        let resolved = false;
        const waiting = afterWrites().then(() => (resolved = true));
        trackRequests()();
        await waiting;
        expect(resolved, 'the stop lets the waiting write go').toBe(true);
        expect(isWriting()).toBe(false);

        trackRequests();
        const next = { method: 'post' };
        visit('start', next);
        visit('finish', saving);
        expect(isWriting(), 'the cut-off visit finishing leaves the next one counted').toBe(true);
        visit('finish', next);
        expect(isWriting()).toBe(false);
        expect(isRequesting()).toBe(false);
    });

    it('clears a request that its stop cut off, and keeps the restarted count from going below zero', async () => {
        await http.processRequest({ method: 'get', url: '/admin/posts/options' });
        expect(isRequesting()).toBe(true);
        const waiting = afterRequests();
        trackRequests()();
        await waiting;
        await nextTask();
        expect(isRequesting()).toBe(false);

        trackRequests();
        await http.processResponse({ status: 200, data: '{}', headers: {} });
        expect(isRequesting()).toBe(false);
        await http.processRequest({ method: 'get', url: '/admin/posts/options' });
        expect(isRequesting(), 'a request after the restart counts').toBe(true);
        await http.processResponse({ status: 200, data: '{}', headers: {} });
        expect(isRequesting()).toBe(false);
    });

    it('ignores an earlier stop once tracking restarted', () => {
        const stop = trackRequests();
        stop();
        const restarted = trackRequests();
        stop();
        expect(trackRequests(), 'the restarted tracking keeps running').toBe(restarted);
        const saving = { method: 'post' };
        visit('start', saving);
        expect(isWriting()).toBe(true);
        visit('finish', saving);
        expect(isWriting()).toBe(false);
    });
});

describe('retryingLockedSession', () => {
    const ok: HttpResponse = { status: 200, data: '{}', headers: {} };
    const locked = (headers: Record<string, string>) =>
        new HttpResponseError('Locked', { status: 423, data: '', headers }, '/admin/posts/1');
    const config: HttpRequestConfig = { method: 'patch', url: '/admin/posts/1', data: { title: 'Rust 2027' } };

    it('sends a request once more after the Retry-After of a 423, and gives up after that', async () => {
        vi.useFakeTimers();
        const request = vi
            .fn<(config: HttpRequestConfig) => Promise<HttpResponse>>()
            .mockRejectedValueOnce(locked({ 'retry-after': '1' }))
            .mockResolvedValueOnce(ok);
        const response = retryingLockedSession({ request }).request(config);
        await vi.advanceTimersByTimeAsync(999);
        expect(request).toHaveBeenCalledTimes(1);
        await vi.advanceTimersByTimeAsync(1);
        await expect(response).resolves.toBe(ok);
        expect(request).toHaveBeenNthCalledWith(2, config);

        request.mockRejectedValue(locked({ 'retry-after': '1' }));
        const again = retryingLockedSession({ request }).request(config);
        const failed = expect(again).rejects.toBeInstanceOf(HttpResponseError);
        await vi.advanceTimersByTimeAsync(1000);
        await failed;
        expect(request, 'one retry, then the 423 stands').toHaveBeenCalledTimes(4);
        vi.useRealTimers();
    });

    it('leaves a 423 without Retry-After, another error and a cancelled request as they are', async () => {
        const password = locked({});
        const request = vi.fn<(config: HttpRequestConfig) => Promise<HttpResponse>>().mockRejectedValue(password);
        await expect(retryingLockedSession({ request }).request(config)).rejects.toBe(password);
        request.mockRejectedValue(new HttpResponseError('Server Error', { status: 500, data: '', headers: {} }));
        await expect(retryingLockedSession({ request }).request(config)).rejects.toBeInstanceOf(HttpResponseError);
        const controller = new AbortController();
        controller.abort();
        request.mockRejectedValue(locked({ 'retry-after': '1' }));
        await expect(
            retryingLockedSession({ request }).request({ ...config, signal: controller.signal }),
        ).rejects.toBeInstanceOf(HttpResponseError);
        expect(request).toHaveBeenCalledTimes(3);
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

    it('waits for a write in flight in the background, and sends nothing once its signal aborts', async () => {
        const request = answering('[]');
        fire('start', 'post');
        const waiting = requestJson({ method: 'get', url: '/admin/posts/fields/tags/options' }, { background: true });
        await Promise.resolve();
        expect(request, 'the write goes first').not.toHaveBeenCalled();
        const controller = new AbortController();
        const aborted = requestJson(
            { method: 'get', url: '/admin/global-search', signal: controller.signal },
            {
                background: true,
            },
        );
        controller.abort();
        fire('finish', 'post');
        await expect(waiting).resolves.toEqual([]);
        await expect(aborted).rejects.toMatchObject({ name: 'AbortError' });
        expect(request).toHaveBeenCalledTimes(1);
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
