// @vitest-environment jsdom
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

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

const url = '/admin/posts/12/actions/publish.schedule-post';

function answer(status: number, body: unknown) {
    const failure = new HttpResponseError('failed', { status, data: JSON.stringify(body), headers: {} }, url);
    const request = vi.fn().mockRejectedValue(failure);
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
    return request;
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

describe("a footer action's modal", () => {
    it("asks for JSON, and hands the parent's invalid input to the parent's modal as it closes", async () => {
        const request = answer(422, { message: 'Invalid.', errors: { published_at: ['Pick a date.', 'Soon.'] } });
        const onFailed = vi.fn();
        const onInvalid = vi.fn();
        renderHook(() => useRecordModal(true, url, undefined, true, { published_at: 'someday' }, onFailed, onInvalid));

        await waitFor(() => expect(onFailed).toHaveBeenCalled());
        expect(onInvalid).toHaveBeenCalledWith({ published_at: 'Pick a date.' });
        expect(toast).not.toHaveBeenCalled();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                headers: expect.objectContaining({
                    Accept: 'application/json',
                    'X-Inertia-Partial-Data': 'actionModal',
                }),
            }),
        );
        expect(new URL(request.mock.calls[0][0].url, 'http://localhost').searchParams.get('input')).toBe(
            JSON.stringify({ published_at: 'someday' }),
        );
    });

    it("shows the policy's message of a refusal as a toast", async () => {
        answer(403, { message: 'Only editors schedule posts.' });
        const onFailed = vi.fn();
        const onInvalid = vi.fn();
        renderHook(() => useRecordModal(true, url, undefined, true, undefined, onFailed, onInvalid));

        await waitFor(() => expect(onFailed).toHaveBeenCalled());
        expect(onInvalid).not.toHaveBeenCalled();
        expect(toast).toHaveBeenCalledWith(
            expect.objectContaining({ status: 'danger', body: 'Only editors schedule posts.' }),
        );
    });
});
