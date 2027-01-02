import { describe, expect, it } from 'vitest';
import { blankListIcon, emptyStateCreates, isBareList, isBlankList, withoutTools } from './blank-list';
import type { Filter, NavigationGroup, Records, Resource, Table, TableQuery } from './contract.gen';

const table = { columns: [], filters: [], searchable: true } as unknown as Table;
const resource = { slug: 'products', table } as unknown as Resource;
const none = { data: [], current_page: 1, total: 0 } as unknown as Records;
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

describe('a blank list', () => {
    it('has no record and nothing that may leave one out', () => {
        expect(isBlankList(resource, none, query)).toBe(true);
        expect(isBlankList(resource, { ...none, data: [{ id: 1 }] } as Records, query)).toBe(false);
    });

    it('is not known before its records arrive', () => {
        expect(isBlankList(resource, undefined, undefined)).toBe(false);
    });

    it.each<[string, Partial<TableQuery>]>([
        ['a search', { search: 'chair' }],
        ["a column's search", { searchColumns: { name: 'chair' } }],
        ['a filter', { filters: { status: 'draft' } }],
        ['a later cursor', { cursor: 'eyJpZCI6MTV9' }],
        ['the calendar, which shows its days', { layout: 'calendar' }],
        ['the planner, which shows its rows', { layout: 'planner' }],
    ])('is none under %s', (_, asked) => {
        expect(isBlankList(resource, none, { ...query, ...asked })).toBe(false);
    });

    it.each<[string, Partial<Table>]>([
        ['a filter at its default', { filters: [{ name: 'status', default: 'open' }] as unknown as Filter[] }],
        ['tabs', { tabs: [{ name: 'all', label: 'All' }] as Table['tabs'] }],
        ['a filter of the trashed', { filters: [{ component: 'TrashedFilter', name: 'trashed' }] as Filter[] }],
    ])('is none in a table with %s', (what, part) => {
        const filters: TableQuery['filters'] = what === 'a filter at its default' ? { status: 'open' } : {};
        expect(isBlankList({ table: { ...table, ...part } }, none, { ...query, filters })).toBe(false);
    });

    it('is bare with another tab or the trash to look in, unless the reader chose one', () => {
        const tabs = [
            { name: 'all', label: 'All' },
            { name: 'drafts', label: 'Drafts' },
        ] as Table['tabs'];
        const filters = [{ component: 'TrashedFilter', name: 'trashed' }] as Filter[];
        const list = { table: { ...table, tabs, filters } };
        expect(isBareList(list, none, query)).toBe(true);
        expect(isBareList(list, none, { ...query, tab: 'all' })).toBe(true);
        expect(isBareList(list, none, { ...query, tab: 'drafts' })).toBe(false);
        expect(isBareList(list, none, { ...query, filters: { trashed: 'only' } })).toBe(false);
    });

    it('is none on a page past the first, or in a lens', () => {
        expect(isBlankList(resource, { ...none, current_page: 2 } as Records, query)).toBe(false);
        expect(isBlankList({ ...resource, lens: 'top-sellers' }, none, query)).toBe(false);
    });

    it('has its New button in the empty state, unless the host draws that', () => {
        expect(emptyStateCreates(resource, none, query)).toBe(true);
        const drawn = { ...table, emptyStateComponent: { component: 'NoProducts' } } as Table;
        expect(emptyStateCreates({ table: drawn }, none, query)).toBe(false);
    });

    it('keeps the trash and what refreshes the list in its toolbar, and nothing to search or lay out', () => {
        const filters = [
            { component: 'SelectFilter', name: 'status' },
            { component: 'TrashedFilter', name: 'trashed' },
        ];
        const live = {
            ...resource,
            table: { ...table, filters, live: { auto: false }, pollingInterval: 5000, pollingToggle: true },
        };
        expect(withoutTools(live as unknown as Resource).table).toMatchObject({
            filters: [{ name: 'trashed' }],
            live: { auto: true },
            pollingInterval: 5000,
            pollingToggle: true,
            searchable: false,
        });
        expect(withoutTools(resource).table.live).toBeUndefined();
    });

    it('shows the icon that the menu gives the resource, unless the table sets its own', () => {
        const menu: NavigationGroup[] = [
            {
                items: [
                    { label: 'Products', url: '/admin/products', activePattern: '/admin/products*', icon: 'package' },
                ],
            },
        ];
        expect(blankListIcon(resource, menu, '/admin/products?sort=-name')).toBe('package');
        expect(blankListIcon({ table: { ...table, emptyStateIcon: 'store' } }, menu, '/admin/products')).toBe('store');
        expect(blankListIcon(resource, undefined, '/admin/products')).toBeUndefined();
    });
});
