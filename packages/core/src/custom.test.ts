import { http, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { fieldOptions } from './custom';

afterEach(() => vi.restoreAllMocks());

function serve(data: unknown) {
    const request = vi
        .fn<(config: HttpRequestConfig) => Promise<object>>()
        .mockResolvedValue({ status: 200, data: JSON.stringify(data), headers: {} });
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as never);
    return request;
}

describe("a field's options", () => {
    const url = '/admin/products/fields/speakers.tags/options';

    it("searches the field's options route by its path, as a select does", async () => {
        const request = serve([{ value: '7', label: 'Rust' }]);
        const options = fieldOptions('/admin/products', 'speakers.tags');
        expect(await options.search('ru')).toEqual([{ value: '7', label: 'Rust' }]);
        await options.search('');
        expect(request.mock.calls.map(([config]) => [config.method, config.url, config.params])).toEqual([
            ['get', url, { search: 'ru' }],
            ['get', url, undefined],
        ]);
    });

    it("names the record that the form edits, whose page's field answers", async () => {
        const request = serve([]);
        const options = fieldOptions('/admin/products', 'speakers.tags', 'a/b');
        await options.search('ru');
        expect(request).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ url: `${url}?record=a%2Fb`, params: { search: 'ru' } }),
        );
    });

    it('asks for the labels of the values, and sends nothing for none', async () => {
        const request = serve([{ value: '7', label: 'Rust' }]);
        const options = fieldOptions('/admin/products', 'speakers.tags');
        expect(await options.labels(['7', '9'])).toEqual([{ value: '7', label: 'Rust' }]);
        expect(await options.labels([])).toEqual([]);
        expect(request).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ method: 'get', url, params: { values: ['7', '9'] } }),
        );
    });

    it("rejects with the route's refusal, for a field that offers no options", async () => {
        vi.spyOn(http, 'getClient').mockReturnValue({
            request: () => Promise.reject(new Error('404')),
        } as never);
        await expect(fieldOptions('/admin/products', 'name').search('a')).rejects.toThrow('404');
    });
});
