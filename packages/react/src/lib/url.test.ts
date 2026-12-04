// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { isSafeUrl } from '@/lib/url';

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
