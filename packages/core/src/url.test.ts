// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { isPanelUrl, isSafeUrl, pathOf } from './url';

describe('isSafeUrl', () => {
    it('allows relative URLs and the web, mail and phone schemes', () => {
        for (const url of [
            '/admin/posts/1',
            'posts/1',
            '?page=2',
            '#top',
            'https://example.com',
            'HTTP://example.com/a:b',
            'mailto:ann@example.com',
            'tel:+1555',
        ]) {
            expect(isSafeUrl(url), url).toBe(true);
        }
    });

    it('refuses a javascript: URL however it is written, and the other schemes', () => {
        for (const url of [
            'javascript:alert(1)',
            ' JavaScript:alert(1)',
            'java\tscript:alert(1)',
            '\u0001javascript:alert(1)',
            'vbscript:x',
            'data:text/html,x',
            'file:///etc/passwd',
        ]) {
            expect(isSafeUrl(url), url).toBe(false);
        }
    });
});

describe('isPanelUrl', () => {
    it("takes the panel's own pages, relative or absolute", () => {
        for (const url of ['/admin', '/admin/posts/1?tab=seo', `${window.location.origin}/admin/posts`]) {
            expect(isPanelUrl(url, '/admin'), url).toBe(true);
        }
    });

    it('refuses another path, a path that only starts alike and another origin', () => {
        for (const url of ['/', '/write/posts', '/administrators', 'https://example.com/admin/posts', 'mailto:a@b.c']) {
            expect(isPanelUrl(url, '/admin'), url).toBe(false);
        }
    });

    it("refuses an address that doesn't parse, rather than throw", () => {
        for (const url of ['http://exa%00mple.com/admin', 'http://[::1/admin', 'https://']) {
            expect(isPanelUrl(url, '/admin'), url).toBe(false);
        }
    });
});

describe('pathOf', () => {
    it('keeps the path and the query alone', () => {
        expect(pathOf('https://example.com/admin/posts/1/edit?tab=seo#title')).toBe('/admin/posts/1/edit?tab=seo');
        expect(pathOf('/admin')).toBe('/admin');
    });
});
