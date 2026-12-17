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
    const session = createActionModal({
        resourceUrl: '/admin/posts',
        action: 'publish',
        key: 'a/b',
        t: ((key: string) => key) as unknown as Translator,
        ...told,
        ...options,
    });
    return { session, ...told };
}

afterEach(() => {
    vi.restoreAllMocks();
    vi.mocked(endSession).mockClear();
});

describe('createActionModal', () => {
    it("reads the record's modal each time it opens, and shows it as loading until it comes", async () => {
        const request = answers({ heading: 'Publish “Hello”?' });
        const { session } = modal();
        const listener = vi.fn();
        session.subscribe(listener);
        session.load();
        expect(session.getSnapshot()).toEqual({ loading: true });
        const shown = { loading: false, modal: { heading: 'Publish “Hello”?' } };
        await vi.waitFor(() => expect(session.getSnapshot()).toEqual(shown));
        expect(request.mock.calls[0][0]).toMatchObject({
            url: '/admin/posts/a%2Fb/action-modal',
            params: { action: 'publish' },
        });

        session.load();
        expect(session.getSnapshot()).toEqual({ loading: true });
        await vi.waitFor(() => expect(session.getSnapshot()).toEqual(shown));
        expect(request).toHaveBeenCalledTimes(2);
        expect(listener).toHaveBeenCalledTimes(3);
    });

    it('drops the answer of a modal that closed', async () => {
        let answer: (value: unknown) => void = () => {};
        const request = client(() => new Promise((resolve) => (answer = resolve)));
        const { session, onFailed } = modal();
        const close = session.load();
        await vi.waitFor(() => expect(request).toHaveBeenCalledOnce());
        close();
        expect(request.mock.calls[0][0].signal?.aborted).toBe(true);
        answer({ status: 200, data: '{"heading":"Late"}', headers: {} });
        await new Promise((resolve) => setTimeout(resolve));
        expect(session.getSnapshot()).toEqual({ loading: true });
        expect(onFailed).not.toHaveBeenCalled();
    });

    it("sends a footer action's parent input, and hands its errors to the parent's modal as it closes", async () => {
        const request = refuses(422, { message: 'Invalid.', errors: { published_at: ['Pick a date.', 'Soon.'] } });
        const { session, notify, onFailed, onInvalid } = modal({
            action: 'publish.schedule-post',
            parentInput: { published_at: 'someday' },
        });
        session.load();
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
        session.load();
        await vi.waitFor(() => expect(onFailed).toHaveBeenCalledOnce());
        expect(onInvalid).not.toHaveBeenCalled();
        expect(notify).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ status: 'danger', body: 'Only editors schedule posts.' }),
        );
    });

    it('tells that the session has ended rather than that the request failed', async () => {
        refuses(401, { message: 'Unauthenticated.' });
        const { session, notify, onFailed } = modal();
        session.load();
        await vi.waitFor(() => expect(onFailed).toHaveBeenCalledOnce());
        expect(endSession).toHaveBeenCalledOnce();
        expect(notify).not.toHaveBeenCalled();
    });
});
