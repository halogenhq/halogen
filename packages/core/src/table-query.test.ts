import { describe, expect, it } from 'vitest';
import type { Filter, Table, TableQuery } from './contract.gen';
import {
    listParams,
    listsTableOrder,
    namespaced,
    querySearches,
    sameSearches,
    searchParams,
    withoutNamespace,
} from './table-query';

const table = { columns: [], filters: [], recordActions: [] } as unknown as Table;

const query: TableQuery = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: null,
    cursor: null,
    perPage: null,
    filters: {},
    tab: null,
};

describe('table query', () => {
    it("holds the list's search under no name, beside each column's", () => {
        expect(querySearches({ ...query, search: 'rust', searchColumns: { email: 'a@' } })).toEqual({
            email: 'a@',
            '': 'rust',
        });
    });

    it('counts a blank search as none', () => {
        expect(sameSearches({ '': '' }, {})).toBe(true);
        expect(sameSearches({ '': '\u0085', name: ' ' }, {})).toBe(true);
        expect(sameSearches({ '': '\ufeff' }, {})).toBe(false);
        expect(sameSearches({ '': 'rust', email: '' }, { '': 'rust' })).toBe(true);
        expect(sameSearches({ '': 'rust' }, { '': 'go' })).toBe(false);
    });

    it("writes the list's search and each column's, a blank one sending none", () => {
        expect(searchParams({ '': 'rust', email: '\u0085' })).toEqual({
            search: 'rust',
            'search_columns[email]': undefined,
        });
    });

    it('writes the query with its changes, leaving out what is unset', () => {
        const current = { ...query, search: 'rust', sort: [{ name: 'title', descending: true }], page: 3 };
        expect(listParams(table, current, undefined, { status: 'draft' }, { page: undefined })).toEqual({
            search: 'rust',
            sort: '-title',
            'filter[status]': 'draft',
        });
    });

    it('sends the open tab of a table with tabs alone', () => {
        expect(listParams(table, query, 'drafts', {}, {})).toEqual({});
        const tabbed = { ...table, tabs: [{ name: 'drafts' }] } as unknown as Table;
        expect(listParams(tabbed, query, 'drafts', {}, {})).toEqual({ tab: 'drafts' });
    });

    it('sends the content locale of a table with translatable columns alone', () => {
        const shown = { ...query, locale: 'vi' };
        expect(listParams(table, shown, undefined, {}, {})).toEqual({});
        const translated = {
            ...table,
            locales: { available: [{ code: 'en', label: 'English' }], active: 'en' },
        } as unknown as Table;
        expect(listParams(translated, shown, undefined, {}, {})).toEqual({ locale: 'vi' });
        expect(listParams(translated, shown, undefined, {}, { locale: 'en' })).toEqual({ locale: 'en' });
    });

    it('sends an empty filter when the user clears filters that have defaults, and none to restore them', () => {
        const filtered = { ...table, filters: [{ name: 'status', default: 'live' } as unknown as Filter] };
        expect(listParams(filtered, query, undefined, {}, {})).toEqual({ 'filter[]': '' });
        expect(listParams(filtered, query, undefined, {}, {}, true)).toEqual({});
    });

    it("keeps an embedded table's keys under its namespace", () => {
        expect(namespaced('posts', { page: 2, 'filter[status]': 'draft' })).toEqual({
            'posts[page]': 2,
            'posts[filter][status]': 'draft',
        });
        expect(withoutNamespace('https://example.com/admin/users/1/edit?posts[page]=2&tab=x', 'posts')).toBe(
            '/admin/users/1/edit?tab=x',
        );
        expect(withoutNamespace('https://example.com/admin/users/1/edit?posts[page]=2', 'posts')).toBe(
            '/admin/users/1/edit',
        );
    });
});

describe('listsTableOrder', () => {
    const sections = { ...table, defaultSort: { column: 'position', descending: false } };
    const sorted = { ...query, sort: [{ name: 'position', descending: false }] };

    it("holds for a list in the table's default sort, without a search, filter, tab, group or sort of the user's", () => {
        expect(listsTableOrder(sorted, sections)).toBe(true);
        expect(listsTableOrder(query, sections)).toBe(true);
        expect(listsTableOrder({ ...query, search: '\u0085', searchColumns: { name: ' ' } }, sections)).toBe(true);
        expect(listsTableOrder({ ...sorted, search: '', filters: { status: '', tags: [] } }, sections)).toBe(true);
        const changes: Partial<TableQuery>[] = [
            { search: 'news' },
            { searchColumns: { name: 'news' } },
            { filters: { status: 'draft' } },
            { tab: 'drafts' },
            { group: { name: 'parent_id', descending: false } },
            { sort: [{ name: 'name', descending: false }] },
            { sort: [{ name: 'position', descending: true }] },
            {
                sort: [
                    { name: 'position', descending: false },
                    { name: 'name', descending: false },
                ],
            },
        ];
        for (const changed of changes) {
            expect(listsTableOrder({ ...sorted, ...changed }, sections)).toBe(false);
        }
    });
});
