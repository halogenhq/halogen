// @vitest-environment jsdom
import { afterEach, describe, expect, it, vi } from 'vitest';
import { isPanelUrl, isSafeUrl, pathOf, requestUrl } from './url';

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

describe('restoreAddress', () => {
    afterEach(() => window.history.replaceState(null, '', '/'));

    const boot = async () => {
        vi.resetModules();
        return (await import('./url')).restoreAddress;
    };

    it("puts the first page's address on a document that has another's, and leaves a later page to its visit", async () => {
        const restore = await boot();
        window.history.replaceState({ page: 1 }, '', '/admin');
        const entries = window.history.length;
        restore('/admin/posts?page=2');
        expect([window.location.pathname, window.location.search]).toEqual(['/admin/posts', '?page=2']);
        expect([window.history.length, window.history.state]).toEqual([entries, { page: 1 }]);
        restore('/admin/tags');
        expect(window.location.pathname).toBe('/admin/posts');
    });

    it('leaves the address that is right, with its fragment', async () => {
        window.history.replaceState(null, '', '/admin/posts#latest');
        (await boot())('/admin/posts');
        expect(window.location.hash).toBe('#latest');
    });
});

it("names a visit's URL as its request does, without the hash", () => {
    expect(requestUrl('/admin/posts?page=2#top')).toBe(`${window.location.origin}/admin/posts?page=2`);
    expect(requestUrl(new URL('https://example.com/a#b'))).toBe('https://example.com/a');
});
