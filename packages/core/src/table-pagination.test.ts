import { describe, expect, it } from 'vitest';
import type { CursorPaginator, Paginator, SimplePaginator } from './paginator';
import type { ResourceRecord } from './schema.gen';
import { extremePages, leavesPagesOut, typedPage } from './table-pagination';

const numbered = (current_page: number, last_page: number) =>
    ({
        data: [],
        current_page,
        last_page,
        per_page: 10,
        total: last_page * 10,
        from: 1,
        to: 10,
        links: [],
    }) as Paginator<ResourceRecord>;

const link = (page: number | null) => ({ url: null, label: page ? String(page) : '...', page, active: false });

describe('table pagination', () => {
    it('leads to the first and the last pages unless they show', () => {
        expect(extremePages(numbered(3, 9))).toEqual({ first: { page: 1 }, last: { page: 9 } });
        expect(extremePages(numbered(1, 9))).toEqual({ first: null, last: { page: 9 } });
        expect(extremePages(numbered(9, 9))).toEqual({ first: { page: 1 }, last: null });
    });

    it('leads to the first page alone without a count of the pages', () => {
        const simple = {
            data: [],
            current_page: 4,
            per_page: 10,
            from: 31,
            to: 40,
        } as unknown as SimplePaginator<ResourceRecord>;
        expect(extremePages(simple)).toEqual({ first: { page: 1 }, last: null });
        const cursor = {
            data: [],
            per_page: 10,
            next_cursor: 'b',
            prev_cursor: 'a',
        } as CursorPaginator<ResourceRecord>;
        expect(extremePages(cursor)).toEqual({ first: { cursor: undefined }, last: null });
        expect(extremePages({ ...cursor, prev_cursor: null })).toEqual({ first: null, last: null });
    });

    it('tells when the links leave pages out', () => {
        expect(leavesPagesOut([link(null), link(1), link(2), link(null)])).toBe(false);
        expect(leavesPagesOut([link(null), link(1), link(null), link(9), link(null)])).toBe(true);
    });

    it('reads a typed page among the pages', () => {
        expect(typedPage(' 7 ', 9)).toBe(7);
        for (const text of ['0', '10', '2.5', 'two', '']) expect(typedPage(text, 9)).toBeNull();
    });
});
