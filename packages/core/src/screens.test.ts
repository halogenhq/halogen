import { http, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { screenPartData } from './screens';

afterEach(() => vi.restoreAllMocks());

describe('screens', () => {
    it('read a part under its own query', async () => {
        const request = vi.fn<(config: HttpRequestConfig) => Promise<unknown>>(async () => ({
            status: 200,
            headers: {},
            data: '{}',
        }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await screenPartData('/admin/screens/s1/0', { page: 2, sort: '-title' });
        expect(request.mock.calls.map(([config]) => [config.method, config.url, config.params])).toEqual([
            ['get', '/admin/screens/s1/0', { page: 2, sort: '-title' }],
        ]);
    });
});
