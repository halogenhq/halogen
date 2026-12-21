import { describe, expect, it } from 'vitest';
import { listOf, withList } from './record-navigation';

describe('listOf', () => {
    it("reads the list's query from the page's address, and tells the bare list from none", () => {
        expect(listOf('/admin/comments/7/edit?list=tab%3Dpending%26sort%3D-id')).toBe('tab=pending&sort=-id');
        expect(listOf('/admin/comments/7/edit?list=')).toBe('');
        expect(listOf('/admin/comments/7/edit?locale=vi')).toBeUndefined();
    });
});

describe('withList', () => {
    const record = '/admin/comments/7';

    it("keeps the list on the record's own pages", () => {
        expect(withList(record, record, 'tab=pending&sort=-id')).toBe(
            '/admin/comments/7?list=tab%3Dpending%26sort%3D-id',
        );
        expect(withList(`${record}/edit`, record, '')).toBe('/admin/comments/7/edit?list=');
        expect(withList('http://localhost/admin/comments/7/edit', record, '')).toBe(
            'http://localhost/admin/comments/7/edit?list=',
        );
    });

    it('leaves every other address as it is', () => {
        for (const url of [
            '/admin/comments',
            '/admin/comments/70',
            '/admin/comments/7/receipt?signature=a1',
            '/admin/comments/7#replies',
            'https://example.com/admin/comments/7',
            'mailto:lan@example.com',
        ])
            expect(withList(url, record, 'tab=pending')).toBe(url);
        expect(withList(record, record, undefined)).toBe(record);
    });
});
