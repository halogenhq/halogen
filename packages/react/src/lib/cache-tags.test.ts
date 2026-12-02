import { describe, expect, it } from 'vitest';
import { linkCacheTags } from '@/lib/cache-tags';

const page = 'https://panel.test/admin/posts';

describe('linkCacheTags', () => {
    it('tags a link into a resource with the resource', () => {
        expect(linkCacheTags('/admin', '/admin/posts', page)).toEqual(['halogen:posts']);
        expect(linkCacheTags('/admin', '/admin/posts/1/edit', page)).toEqual(['halogen:posts']);
        expect(linkCacheTags('/admin', '/admin/posts?search=bob', page)).toEqual(['halogen:posts']);
    });

    it("tags an absolute link on the page's origin as the relative one", () => {
        expect(linkCacheTags('/admin', 'https://panel.test/admin/posts/1', page)).toEqual(['halogen:posts']);
    });

    it('leaves the dashboard and links outside the panel untagged', () => {
        expect(linkCacheTags('/admin', '/admin', page)).toEqual([]);
        expect(linkCacheTags('/admin', '/administrators', page)).toEqual([]);
        expect(linkCacheTags('/admin', 'https://example.com/admin/posts', page)).toEqual([]);
    });
});
