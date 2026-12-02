import { describe, expect, it } from 'vitest';
import { linkCacheTags } from '@/lib/cache-tags';

describe('linkCacheTags', () => {
    it('tags a link into a resource with the resource', () => {
        expect(linkCacheTags('/admin', '/admin/posts')).toEqual(['halogen:posts']);
        expect(linkCacheTags('/admin', '/admin/posts/1/edit')).toEqual(['halogen:posts']);
        expect(linkCacheTags('/admin', '/admin/posts?search=bob')).toEqual(['halogen:posts']);
    });

    it('leaves the dashboard and links outside the panel untagged', () => {
        expect(linkCacheTags('/admin', '/admin')).toEqual([]);
        expect(linkCacheTags('/admin', '/administrators')).toEqual([]);
        expect(linkCacheTags('/admin', 'https://example.com/admin/posts')).toEqual([]);
    });
});
