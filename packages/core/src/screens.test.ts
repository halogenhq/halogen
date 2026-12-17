import { http, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { changeScreen, deleteScreen, saveScreen, screenPartData } from './screens';

afterEach(() => vi.restoreAllMocks());

describe('screens', () => {
    it("are kept from a call's screen, changed, deleted, and read part by part", async () => {
        const request = vi.fn<(config: HttpRequestConfig) => Promise<unknown>>(async () => ({
            status: 200,
            headers: {},
            data: '{}',
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const url = '/admin/screens';
        const source = { conversationId: 'c1', toolCallId: 't1' };
        await saveScreen(url, { source, title: 'Review desk' });
        await changeScreen(url, 's/1', { shared: true, pinned: true });
        await deleteScreen(url, 's1');
        await screenPartData('/admin/screens/s1/0', { page: 2, sort: '-title' });
        expect(request.mock.calls.map(([config]) => [config.method, config.url, config.data ?? config.params])).toEqual(
            [
                ['post', url, { source, title: 'Review desk' }],
                ['patch', `${url}/s%2F1`, { shared: true, pinned: true }],
                ['delete', `${url}/s1`, undefined],
                ['get', '/admin/screens/s1/0', { page: 2, sort: '-title' }],
            ],
        );
    });
});
