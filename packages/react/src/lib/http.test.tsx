// @vitest-environment jsdom
import { trackRequests } from '@halogenhq/core';
import type { HttpRequestConfig } from '@inertiajs/core';
import { http } from '@inertiajs/react';
import { cleanup, renderHook, waitFor } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { getJson, useJson } from '@/lib/http';

beforeAll(() => {
    trackRequests();
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

function client(request: (config: HttpRequestConfig) => Promise<{ status: number; data: string; headers: object }>) {
    const mocked = vi.fn(request);
    vi.spyOn(http, 'getClient').mockReturnValue({ request: mocked } as unknown as ReturnType<typeof http.getClient>);
    return mocked;
}

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

describe('getJson', () => {
    it('reads the JSON of a GET once no write is in flight, and at once when it asks to', async () => {
        const request = client(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        fire('start', 'patch');
        const background = getJson('/admin/posts/fields/tags/options', { params: { search: 'an' } });
        const now = getJson('/admin/global-search', { params: { search: 'an' }, background: false });
        await Promise.resolve();
        expect(request).toHaveBeenCalledTimes(1);
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ method: 'get', url: '/admin/global-search' }));
        fire('finish', 'patch');
        await expect(background).resolves.toEqual([{ value: '7', label: 'Ann' }]);
        await expect(now).resolves.toEqual([{ value: '7', label: 'Ann' }]);
        expect(request).toHaveBeenLastCalledWith(
            expect.objectContaining({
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
