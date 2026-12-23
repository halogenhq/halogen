import { describe, expect, it } from 'vitest';
import type { CursorPaginator, Paginator, Records, SimplePaginator } from './contract.gen';
import type { Translator } from './i18n';
import {
    cappedCount,
    cappedTotal,
    extremePages,
    fitsEveryPageSize,
    leavesPagesOut,
    pageTurn,
    paginationSummary,
    recordsTotal,
    shownRecords,
    typedPage,
    withoutCarriedTotal,
} from './table-pagination';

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
        path: '/admin/posts',
        first_page_url: '/admin/posts?page=1',
        last_page_url: `/admin/posts?page=${last_page}`,
        next_page_url: null,
        prev_page_url: null,
    }) satisfies Paginator;

const link = (page: number | null) => ({
    url: null,
    label: page ? String(page) : '...',
    page,
    active: false,
});

describe('table pagination', () => {
    it('leads to the first and the last pages unless they show, carrying the total', () => {
        expect(extremePages(numbered(3, 9))).toEqual({
            first: { page: 1, total: 90 },
            last: { page: 9, total: 90 },
        });
        expect(extremePages(numbered(1, 9))).toEqual({
            first: null,
            last: { page: 9, total: 90 },
        });
        expect(extremePages(numbered(9, 9))).toEqual({
            first: { page: 1, total: 90 },
            last: null,
        });
        expect(extremePages(numbered(3, 9), true)).toEqual({
            first: { page: 1, total: 90 },
            last: null,
        });
    });

    it('knows a total past the count limit, or of a search that found more, as that many and more', () => {
        const page = numbered(1, 1001);
        expect(cappedTotal(page, 10_000)).toBe(10_000);
        expect(recordsTotal(page, 10_000)).toBeNull();
        expect(cappedTotal(numbered(1, 9), 10_000)).toBeNull();
        expect(recordsTotal(numbered(1, 9), 10_000)).toBe(90);
        expect(cappedTotal(numbered(1, 9), null, true)).toBe(90);
        expect(cappedTotal(numbered(1, 9))).toBeNull();
    });

    it('knows a count past the count limit, which counts one record more, as the limit and more', () => {
        expect(cappedCount(10_001, 10_000)).toBe(10_000);
        expect(cappedCount(10_000, 10_000)).toBeNull();
        expect(cappedCount(12, null)).toBeNull();
        expect(cappedCount(12)).toBeNull();
    });

    it('turns a numbered page with its total, and a page without one alone', () => {
        expect(pageTurn(numbered(1, 9), 2)).toEqual({ page: 2, total: 90 });
        const simple = {
            data: [],
            current_page: 1,
            per_page: 10,
            from: 1,
            to: 10,
        } as unknown as SimplePaginator;
        expect(pageTurn(simple, 2)).toEqual({ page: 2 });
    });

    it('keeps no carried total in the query that the browser stores', () => {
        expect(withoutCarriedTotal('sort=title&page=3&total=230&filter%5Bstage%5D=draft')).toBe(
            'sort=title&page=3&filter%5Bstage%5D=draft',
        );
        expect(withoutCarriedTotal('total=4')).toBe('');
        expect(withoutCarriedTotal('')).toBe('');
        expect(withoutCarriedTotal('totals=4')).toBe('totals=4');
    });

    it('leads to the first page alone without a count of the pages', () => {
        const simple = {
            data: [],
            current_page: 4,
            per_page: 10,
            from: 31,
            to: 40,
        } as unknown as SimplePaginator;
        expect(extremePages(simple)).toEqual({ first: { page: 1 }, last: null });
        const cursor = {
            data: [],
            path: '/admin/posts',
            per_page: 10,
            next_cursor: 'b',
            next_page_url: '/admin/posts?cursor=b',
            prev_cursor: 'a',
            prev_page_url: '/admin/posts?cursor=a',
        } satisfies CursorPaginator;
        expect(extremePages(cursor)).toEqual({
            first: { cursor: undefined },
            last: null,
        });
        expect(extremePages({ ...cursor, prev_cursor: null })).toEqual({
            first: null,
            last: null,
        });
    });

    it('tells when the links leave pages out', () => {
        expect(leavesPagesOut([link(null), link(1), link(2), link(null)])).toBe(false);
        expect(leavesPagesOut([link(null), link(1), link(null), link(9), link(null)])).toBe(true);
    });

    it('reads a typed page among the pages', () => {
        expect(typedPage(' 7 ', 9)).toBe(7);
        expect(typedPage('\u00857\u0085', 9)).toBe(7);
        for (const text of ['0', '10', '2.5', 'two', '', '\ufeff7']) expect(typedPage(text, 9)).toBeNull();
    });

    // B7: a client-side table's search that kept no row showed the empty state beside "Showing 1 to 7".
    it('counts the rows that a client-side table shows of its one page', () => {
        const page = { ...numbered(1, 1), data: [{ id: 1 }, { id: 2 }], total: 2, to: 2 };
        expect(shownRecords(page, [])).toMatchObject({ data: [], total: 0, from: null, to: null, last_page: 1 });
        expect(shownRecords(page, [{ id: 2 }])).toMatchObject({ total: 1, from: 1, to: 1 });
        const simple: SimplePaginator = {
            data: [{ id: 1 }],
            current_page: 1,
            current_page_url: '/admin/posts?page=1',
            first_page_url: '/admin/posts?page=1',
            path: '/admin/posts',
            per_page: 10,
            from: 1,
            to: 1,
            next_page_url: null,
            prev_page_url: null,
        };
        expect(shownRecords(simple, [])).toMatchObject({ data: [], from: null, to: null });
    });

    it('sums up the page as the paginator knows it, and a capped total as that many and more', () => {
        const t: Translator = (key, replacements) => `${key} ${JSON.stringify(replacements ?? {})}`;
        const summary = (records: Records, capped?: number) =>
            paginationSummary(records, { modelLabel: 'venue', pluralModelLabel: 'venues' }, t, capped);
        expect(summary(numbered(2, 9))).toBe('table.pagination.range {"from":1,"to":10,"count":90}');
        expect(summary(numbered(2, 9), 50)).toBe('table.pagination.capped_range {"from":1,"to":10,"count":50}');
        expect(summary({ ...numbered(1, 0), total: 0 })).toBe('table.pagination.empty {}');
        const cursor = { data: [{}, {}], next_cursor: 'abc' } as unknown as CursorPaginator;
        expect(summary(cursor)).toBe('table.pagination.results {"count":2}');
        const simple = { data: [], from: 11, to: null } as unknown as SimplePaginator;
        expect(summary(simple)).toBe('table.pagination.simple_range {"from":11,"to":11}');
    });

    it('counts the records of a list on one page by their label', () => {
        const t: Translator = (key, replacements) => `${key} ${JSON.stringify(replacements ?? {})}`;
        const summary = (records: Records, capped?: number) =>
            paginationSummary(records, { modelLabel: 'venue', pluralModelLabel: 'venues' }, t, capped);
        const two = { ...numbered(1, 1), data: [{ id: 1 }, { id: 2 }], total: 2 };
        expect(summary(two)).toBe('table.records {"count":2,"label":"venues"}');
        expect(summary({ ...two, data: [{ id: 1 }], total: 1 })).toBe('table.records {"count":1,"label":"venue"}');
        expect(summary(two, 2), 'a capped total may have more').toBe(
            'table.pagination.capped_range {"from":1,"to":10,"count":2}',
        );
        const cursor = { data: [{}, {}], next_cursor: null, prev_cursor: null } as unknown as CursorPaginator;
        expect(summary(cursor)).toBe('table.records {"count":2,"label":"venues"}');
        const simple = {
            data: [{}],
            current_page: 1,
            from: 1,
            to: 1,
            next_page_url: null,
        } as unknown as SimplePaginator;
        expect(summary(simple)).toBe('table.records {"count":1,"label":"venue"}');
        expect(summary({ ...simple, next_page_url: '/admin/venues?page=2' })).toContain('simple_range');
    });
});

describe('fitsEveryPageSize', () => {
    const page = (records: number, last_page = 1) => ({
        ...numbered(1, last_page),
        data: Array.from({ length: records }, (_, id) => ({ id })),
        total: records,
    });

    it('holds for a list that the smallest size shows whole', () => {
        expect(fitsEveryPageSize(page(10), [25, 10, 50])).toBe(true);
        expect(fitsEveryPageSize(page(11), [25, 10, 50])).toBe(false);
        expect(fitsEveryPageSize(page(10, 2), [10, 25])).toBe(false);
    });

    it('fails for a count that stopped at its cap', () => {
        expect(fitsEveryPageSize(page(10), [10, 25], 1000)).toBe(false);
    });
});
