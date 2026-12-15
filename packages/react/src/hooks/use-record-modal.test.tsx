// @vitest-environment jsdom
import { endSession } from '@halogenhq/core';
import { HttpResponseError } from '@inertiajs/core';
import { http, usePage } from '@inertiajs/react';
import { cleanup, renderHook, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { useRecordModal } from '@/hooks/use-record-modal';
import { toast } from '@/lib/toast';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

vi.mock('@halogenhq/core', async (original) => ({
    ...(await original<typeof import('@halogenhq/core')>()),
    endSession: vi.fn(),
}));

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

const resourceUrl = '/admin/posts';

function client(request: (config: { url: string; params?: Record<string, unknown> }) => Promise<unknown>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

function answer(status: number, body: unknown) {
    const failure = new HttpResponseError('failed', { status, data: JSON.stringify(body), headers: {} }, resourceUrl);
    return client(() => Promise.reject(failure));
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/posts',
        component: 'Halogen/Resources/Index',
        version: '1',
        props: { panel: { path: '/admin', locale: 'en' }, translations },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
});

const options = { loads: true, resourceUrl, key: '12', open: true, onFailed: () => {} };

describe("a record's modal", () => {
    it("reads the record's action modal for the action, each time the modal opens", async () => {
        const request = client(async () => ({ status: 200, data: '{"heading":"Publish “Hello”?"}', headers: {} }));
        const { result, rerender } = renderHook(
            (open: boolean) => useRecordModal({ ...options, action: 'publish', open }),
            {
                initialProps: true,
            },
        );

        await waitFor(() => expect(result.current).toEqual({ loading: false, modal: { heading: 'Publish “Hello”?' } }));
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'get',
                url: '/admin/posts/12/action-modal',
                params: { action: 'publish' },
                headers: expect.objectContaining({ Accept: 'application/json' }),
            }),
        );
        rerender(false);
        rerender(true);
        await waitFor(() => expect(request).toHaveBeenCalledTimes(2));
    });

    it('reads nothing for a modal that shows nothing of its record', async () => {
        const request = client(async () => ({ status: 200, data: '{}', headers: {} }));
        const { result } = renderHook(() => useRecordModal({ ...options, loads: false, action: 'archive' }));
        await Promise.resolve();
        expect(result.current).toEqual({ loading: false });
        expect(request).not.toHaveBeenCalled();
    });
});

describe("a runner's one modal", () => {
    it('drops what an earlier action read of its record', async () => {
        client(async () => ({ status: 200, data: '{"heading":"Publish “Hello”?"}', headers: {} }));
        const { result, rerender } = renderHook(
            (action: { action: string; loads: boolean }) => useRecordModal({ ...options, ...action }),
            { initialProps: { action: 'publish', loads: true } },
        );
        await waitFor(() => expect(result.current.modal).toBeDefined());

        rerender({ action: 'archive', loads: false });
        expect(result.current).toEqual({ loading: false });
    });
});

describe("a footer action's modal", () => {
    it("sends the parent's input, and hands its invalid input to the parent's modal as it closes", async () => {
        const request = answer(422, { message: 'Invalid.', errors: { published_at: ['Pick a date.', 'Soon.'] } });
        const onFailed = vi.fn();
        const onInvalid = vi.fn();
        renderHook(() =>
            useRecordModal({
                ...options,
                action: 'publish.schedule-post',
                parentInput: { published_at: 'someday' },
                onFailed,
                onInvalid,
            }),
        );

        await waitFor(() => expect(onFailed).toHaveBeenCalled());
        expect(onInvalid).toHaveBeenCalledWith({ published_at: 'Pick a date.' });
        expect(toast).not.toHaveBeenCalled();
        expect(request.mock.calls[0][0].params).toEqual({
            action: 'publish.schedule-post',
            input: JSON.stringify({ published_at: 'someday' }),
        });
    });

    it("shows the policy's message of a refusal as a toast", async () => {
        answer(403, { message: 'Only editors schedule posts.' });
        const onFailed = vi.fn();
        const onInvalid = vi.fn();
        renderHook(() => useRecordModal({ ...options, action: 'publish.schedule-post', onFailed, onInvalid }));

        await waitFor(() => expect(onFailed).toHaveBeenCalled());
        expect(onInvalid).not.toHaveBeenCalled();
        expect(toast).toHaveBeenCalledWith(
            expect.objectContaining({ status: 'danger', body: 'Only editors schedule posts.' }),
        );
    });

    it('tells that the session has ended rather than that the request failed', async () => {
        answer(401, { message: 'Unauthenticated.' });
        const onFailed = vi.fn();
        renderHook(() => useRecordModal({ ...options, action: 'publish', onFailed }));

        await waitFor(() => expect(onFailed).toHaveBeenCalled());
        expect(endSession).toHaveBeenCalledOnce();
        expect(toast).not.toHaveBeenCalled();
    });
});
