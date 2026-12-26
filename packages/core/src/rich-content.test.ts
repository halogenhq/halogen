// @vitest-environment jsdom
import { http, HttpResponseError } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    BlockInvalid,
    editorUrl,
    markdownImage,
    previewBlock,
    searchMentions,
    storedBlockPreview,
    withImageSources,
    withStoredBlocks,
} from './rich-content';

function client(request: (...args: unknown[]) => Promise<unknown>) {
    vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
}

afterEach(() => {
    vi.restoreAllMocks();
});

describe('searchMentions', () => {
    it('names the record that the form edits after the path', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '[]', headers: {} }));
        client(request);
        await searchMentions(editorUrl('/admin/posts', 'content', '7'), 'an');
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({ url: '/admin/posts/fields/content/mentions?record=7', params: { search: 'an' } }),
        );
    });

    it('searches by what the user typed', async () => {
        const request = vi.fn(async () => ({ status: 200, data: '[{"value":"7","label":"Ann"}]', headers: {} }));
        client(request);
        const options = await searchMentions(editorUrl('/admin/posts', 'content'), 'an');
        expect(options).toEqual([{ value: '7', label: 'Ann' }]);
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
                data: { meetup_id: '3' },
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
                data: { source: 'A' },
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

describe('withStoredBlocks', () => {
    it('shows each block as the server previews it, and says so of one that it refuses', async () => {
        const refused = { status: 404, data: '{}', headers: {} };
        const request = vi.fn(async (config: unknown) => {
            if (!(config as { url: string }).url.includes('/meetup-card/')) {
                throw new HttpResponseError('Request failed with status 404', refused);
            }
            return { status: 200, data: '{"config":{},"preview":"<aside>Rust night</aside>"}', headers: {} };
        });
        client(request);
        const block = (id: string) =>
            `<div data-type="customBlock" data-id="${id}" data-config="{&quot;meetup_id&quot;:12}"></div>`;
        const shown = await withStoredBlocks(
            '/admin/posts/fields/content',
            `<p>Hi</p>${block('meetup-card')}${block('poll')}`,
            'No preview',
        );
        expect(shown).toContain('<p>Hi</p>');
        expect(shown).toContain('<aside>Rust night</aside></div>');
        expect(shown).toContain('>No preview</div>');
        expect(request).toHaveBeenCalledWith(expect.objectContaining({ data: { meetup_id: 12 } }));
    });
});
