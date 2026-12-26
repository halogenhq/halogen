import { http, HttpResponseError } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { createActionModal, type ActionModalOptions } from './action-modal';
import type { Translator } from './i18n';
import { endSession } from './session-ended';

vi.mock('./session-ended', () => ({ endSession: vi.fn() }));

type Request = { url: string; params?: Record<string, unknown>; signal?: AbortSignal };

function client(request: (config: Request) => Promise<unknown>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

const answers = (body: unknown) => client(async () => ({ status: 200, data: JSON.stringify(body), headers: {} }));

const refuses = (status: number, body: unknown) =>
    client(async () => {
        throw new HttpResponseError('failed', { status, data: JSON.stringify(body), headers: {} }, '/admin/posts');
    });

function modal(options: Partial<ActionModalOptions> = {}) {
    const told = { notify: vi.fn(), onFailed: vi.fn(), onInvalid: vi.fn() };
    const all: ActionModalOptions = {
        resourceUrl: '/admin/posts',
        action: 'publish',
        key: 'a/b',
        loads: true,
        open: true,
        t: ((key: string) => key) as unknown as Translator,
        ...told,
        ...options,
    };
    const session = createActionModal(all);
    const change = (changes: Partial<ActionModalOptions>) => session.setOptions({ ...all, ...changes });
    return { session, change, ...told };
}

afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(endSession).mockClear();
});

describe('createActionModal', () => {
    it("reads the record's modal each time it opens, and shows it as loading until it comes", async () => {
        const request = answers({ heading: 'Publish “Hello”?' });
        const { session, change } = modal();
        const listener = vi.fn();
        session.subscribe(listener);
        expect(request, 'nothing reads before the modal is drawn').not.toHaveBeenCalled();
        session.start();
        expect(session.getSnapshot()).toMatchObject({ loading: true });
        const shown = { loading: false, modal: { heading: 'Publish “Hello”?' } };
        await vi.waitFor(() => expect(session.getSnapshot()).toMatchObject(shown));
        expect(request.mock.calls[0][0]).toMatchObject({
            url: '/admin/posts/a%2Fb/action-modal',
            params: { action: 'publish' },
        });

        change({ open: false });
        expect(request).toHaveBeenCalledOnce();
        change({ open: true });
        expect(session.getSnapshot()).toMatchObject({ loading: true });
        await vi.waitFor(() => expect(session.getSnapshot()).toMatchObject(shown));
        expect(request).toHaveBeenCalledTimes(2);
        expect(listener).toHaveBeenCalledTimes(3);
    });

    it('gives each opening a signal, which aborts as the modal closes or leaves the page', () => {
        const { session, change } = modal({ loads: false });
        const stop = session.start();
        const first = session.getSnapshot().signal;
        change({ loads: false, open: false });
        expect(first.aborted).toBe(true);
        change({ loads: false });
        const second = session.getSnapshot().signal;
        expect([second === first, second.aborted]).toEqual([false, false]);
        stop();
        expect(second.aborted).toBe(true);
    });

    it('reads again for another record or action, and nothing for a modal that shows nothing of its record', () => {
        const request = answers({});
        const { session, change } = modal();
        session.start();
        change({ key: '7' });
        change({ key: '7', action: 'archive' });
        expect(request.mock.calls.map(([config]) => [config.url, config.params?.action])).toEqual([
            ['/admin/posts/a%2Fb/action-modal', 'publish'],
            ['/admin/posts/7/action-modal', 'publish'],
            ['/admin/posts/7/action-modal', 'archive'],
        ]);
        expect(request.mock.calls[0][0].signal?.aborted, 'the read that another replaces').toBe(true);

        change({ loads: false, key: '8' });
        change({ loads: true, key: undefined });
        expect(request).toHaveBeenCalledTimes(3);
        expect(session.getSnapshot()).toMatchObject({ loading: true });
        change({ loads: false });
        expect(session.getSnapshot()).toMatchObject({ loading: false });
    });

    it('drops the answer of a modal that closed', async () => {
        let answer: (value: unknown) => void = () => {};
        const request = client(() => new Promise((resolve) => (answer = resolve)));
        const { session, change, onFailed } = modal();
        session.start();
        await vi.waitFor(() => expect(request).toHaveBeenCalledOnce());
        change({ open: false });
        expect(request.mock.calls[0][0].signal?.aborted).toBe(true);
        answer({ status: 200, data: '{"heading":"Late"}', headers: {} });
        await new Promise((resolve) => setTimeout(resolve));
        expect(session.getSnapshot()).toMatchObject({ loading: true });
        expect(onFailed).not.toHaveBeenCalled();
    });

    it('drops the read of a modal that is gone', () => {
        const request = answers({});
        const { session } = modal();
        const stop = session.start();
        stop();
        expect(request.mock.calls[0][0].signal?.aborted).toBe(true);
    });

    it("sends a footer action's parent input, and hands its errors to the parent's modal as it closes", async () => {
        const request = refuses(422, { message: 'Invalid.', errors: { published_at: ['Pick a date.', 'Soon.'] } });
        const { session, notify, onFailed, onInvalid } = modal({
            action: 'publish.schedule-post',
            parentInput: { published_at: 'someday' },
        });
        session.start();
        await vi.waitFor(() => expect(onFailed).toHaveBeenCalledOnce());
        expect(onInvalid).toHaveBeenCalledExactlyOnceWith({ published_at: 'Pick a date.' });
        expect(notify).not.toHaveBeenCalled();
        expect(request.mock.calls[0][0].params).toEqual({
            action: 'publish.schedule-post',
            input: JSON.stringify({ published_at: 'someday' }),
        });
    });

    it("shows the policy's message of a refusal as a toast, and closes", async () => {
        refuses(403, { message: 'Only editors schedule posts.' });
        const { session, notify, onFailed, onInvalid } = modal();
        session.start();
        await vi.waitFor(() => expect(onFailed).toHaveBeenCalledOnce());
        expect(onInvalid).not.toHaveBeenCalled();
        expect(notify).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ status: 'danger', body: 'Only editors schedule posts.' }),
        );
    });

    it('tells that the session has ended rather than that the request failed', async () => {
        refuses(401, { message: 'Unauthenticated.' });
        const { session, notify, onFailed } = modal();
        session.start();
        await vi.waitFor(() => expect(onFailed).toHaveBeenCalledOnce());
        expect(endSession).toHaveBeenCalledOnce();
        expect(notify).not.toHaveBeenCalled();
    });
});
