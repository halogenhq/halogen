// @vitest-environment jsdom
import { http, HttpResponseError } from '@inertiajs/core';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import {
    BlockInvalid,
    editorUrl,
    markdownImage,
    previewBlock,
    searchMentions,
    storedBlockPreview,
    withImageSources,
} from './rich-content';
import { trackRequests } from './writes';

beforeAll(() => {
    trackRequests();
});

function fire(name: 'start' | 'finish', method: string) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));
}

function client(request: (...args: unknown[]) => Promise<unknown>) {
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
}

afterEach(() => {
    vi.restoreAllMocks();
});

describe('searchMentions', () => {
    it('searches once no save is in flight', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        client(request);
        fire('start', 'patch');
        const options = searchMentions(editorUrl('/admin/posts', 'content'), 'an');
        await Promise.resolve();
        expect(request, 'the save goes first').not.toHaveBeenCalled();
        fire('finish', 'patch');
        await expect(options).resolves.toEqual([{ value: '7', label: 'Ann' }]);
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'get',
                url: '/admin/posts/fields/content/mentions',
                params: { search: 'an' },
            }),
        );
    });
});

describe('previewBlock', () => {
    it('posts the values and answers the config and the preview', async () => {
        const request = vi.fn(async () => ({
            status: 200,
            data: '{"config":{"meetup_id":3},"preview":"<aside>Rust night</aside>"}',
            headers: {},
        }));
        client(request);
        await expect(previewBlock('/admin/posts/fields/content', 'meetup-card', { meetup_id: '3' })).resolves.toEqual({
            config: { meetup_id: 3 },
            preview: '<aside>Rust night</aside>',
        });
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'post',
                url: '/admin/posts/fields/content/blocks/meetup-card',
                data: '{"meetup_id":"3"}',
            }),
        );
    });

    it("rejects invalid values with their fields' errors", async () => {
        const response = {
            status: 422,
            data: '{"message":"Invalid","errors":{"meetup_id":["Pick a meetup."]}}',
            headers: {},
        };
        client(async () => {
            throw new HttpResponseError('Invalid', response as never);
        });
        const failure = await previewBlock('/admin/posts/fields/content', 'meetup-card', {}).catch((error) => error);
        expect(failure).toBeInstanceOf(BlockInvalid);
        expect((failure as BlockInvalid).errors).toEqual({ meetup_id: 'Pick a meetup.' });
    });

    it('asks once for each stored block and config', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '{"config":{},"preview":"<p>A</p>"}', headers: {} }));
        client(request);
        const first = storedBlockPreview('/admin/posts/fields/content', 'quote', { source: 'A' });
        const second = storedBlockPreview('/admin/posts/fields/content', 'quote', { source: 'A' });
        await expect(Promise.all([first, second])).resolves.toEqual(['<p>A</p>', '<p>A</p>']);
        expect(request).toHaveBeenCalledTimes(1);
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                method: 'post',
                url: '/admin/posts/fields/content/blocks/quote/preview',
                data: '{"source":"A"}',
            }),
        );
    });
});

describe('Markdown images', () => {
    it('writes an attached image with its token, and shows it from its source', () => {
        const image = markdownImage('screen [1].png', 'tok3n==');
        expect(image).toBe('![screen \\[1\\].png](tok3n==)');
        expect(withImageSources(`See ${image} and ${image}`, new Map([['tok3n==', 'blob:x']]))).toBe(
            'See ![screen \\[1\\].png](blob:x) and ![screen \\[1\\].png](blob:x)',
        );
    });
});
