// @vitest-environment jsdom
import type { HttpRequestConfig } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { cleanup, renderHook, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { getJson, useJson } from '@/lib/http';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function client(request: (config: HttpRequestConfig) => Promise<{ status: number; data: string; headers: object }>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

describe('getJson', () => {
    it('reads the JSON of a GET', async () => {
        const request = client(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        const options = await getJson('/admin/posts/fields/tags/options', { params: { search: 'an' } });
        expect(options).toEqual([{ value: '7', label: 'Ann' }]);
        expect(request).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({
                method: 'get',
                url: '/admin/posts/fields/tags/options',
                params: { search: 'an' },
                headers: { Accept: 'application/json' },
            }),
        );
    });
});

describe('useJson', () => {
    it('reads the JSON of its URL and params, and aborts the read that a change replaces', async () => {
        const signals: AbortSignal[] = [];
        // The first record's read never answers, so only an abort ends it.
        const request = client(({ params, signal }) => {
            signals.push(signal!);
            if (params?.record === '1') return new Promise<never>(() => {});
            return Promise.resolve({ status: 200, data: JSON.stringify({ record: params?.record }), headers: {} });
        });
        const { result, rerender } = renderHook(
            (record: string) =>
                useJson<{ record: string }>('/admin/categories/fields/parent_id/options', { params: { record } }),
            { initialProps: '1' },
        );
        expect(result.current.loading).toBe(true);
        await waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        rerender('2');
        await waitFor(() => expect(result.current.data).toEqual({ record: '2' }));
        expect(result.current.loading).toBe(false);
        expect(signals[0].aborted, 'the first read gave way to the second').toBe(true);
        expect(signals[1].aborted).toBe(false);
    });

    it('holds a failure, reads again on reload, and reads nothing without a URL', async () => {
        let online = false;
        const request = client(async () => {
            if (!online) throw new Error('offline');
            return { status: 200, data: '{"ok":true}', headers: {} };
        });
        const { result } = renderHook(() => useJson<{ ok: boolean }>('/admin/categories/news/record-view'));
        await waitFor(() => expect(result.current.error).toBeInstanceOf(Error));
        online = true;
        result.current.reload();
        await waitFor(() => expect(result.current.data).toEqual({ ok: true }));
        expect(request).toHaveBeenCalledTimes(2);

        const { result: idle } = renderHook(() => useJson(null));
        expect(idle.current).toEqual(expect.objectContaining({ data: undefined, loading: false }));
    });
});
