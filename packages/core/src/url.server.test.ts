import { expect, it } from 'vitest';
import { linkCacheTags } from './cache-tags';
import { isPanelUrl, isSafeUrl, pageAddress, pathOf } from './url';

it('reads a URL where no browser renders the page', () => {
    expect(pageAddress()).toBe('http://localhost');
    expect(isSafeUrl('/admin/posts')).toBe(true);
    expect(isSafeUrl('javascript:alert(1)')).toBe(false);
    expect(isPanelUrl('/admin/posts', '/admin')).toBe(true);
    expect(pathOf('https://example.com/admin/posts?page=2')).toBe('/admin/posts?page=2');
    expect(linkCacheTags('/admin', '/admin/posts')).toEqual(linkCacheTags('/admin', 'http://localhost/admin/posts'));
});
