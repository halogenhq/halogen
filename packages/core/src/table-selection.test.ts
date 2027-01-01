import { describe, expect, it, vi } from 'vitest';
import type { TableQuery } from './contract.gen';
import {
    createSelection,
    isOfferedOnPage,
    selectionCount,
    type HeldSelection,
    type SelectionOptions,
    isTypedCount,
} from './table-selection';

const query: TableQuery = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
    tab: null,
};

// A list on its first page, whose rows may each be selected.
function list(options: Partial<SelectionOptions> = {}) {
    const selection = createSelection({ query, rows: ['1', '2', '3'], ...options });
    return {
        selection,
        keys: () => [...selection.getSnapshot().keys],
        show: (next: Partial<SelectionOptions>) => selection.setOptions({ query, rows: ['1', '2', '3'], ...next }),
    };
}

describe('createSelection', () => {
    it('selects the records of a link in place of the others, on whatever page they are', () => {
        const { selection, keys } = list({ versions: { '1': '"v3"', '2': '"v5"' } });
        selection.selectAll();
        selection.selectOnly(['2', '9'], { '2': '"v4"' });
        expect(keys()).toEqual(['2', '9']);
        expect(selection.getSnapshot().allMatching).toBe(false);
        expect(selection.versions()).toEqual({ '2': '"v4"' });
    });

    it('selects and deselects rows, and tells which of the page are', () => {
        const { selection, keys } = list();
        const listener = vi.fn();
        const stop = selection.subscribe(listener);
        expect(selection.getSnapshot().page).toBe('none');
        selection.toggle('1', true);
        selection.toggle('3', true);
        expect(keys()).toEqual(['1', '3']);
        expect(selection.getSnapshot().page).toBe('some');
        selection.toggleRow('2');
        expect(selection.getSnapshot().page).toBe('all');
        selection.toggleRow('1');
        selection.toggleRow('9');
        expect(keys(), 'a row that may not be selected stays so').toEqual(['3', '2']);
        expect(listener).toHaveBeenCalledTimes(4);
        stop();
        selection.togglePage(false);
        expect(keys()).toEqual([]);
        expect(listener).toHaveBeenCalledTimes(4);
    });

    it('leaves out a record that is gone, selected or deselected', () => {
        const { selection, keys, show } = list();
        selection.toggle('1', true);
        selection.toggle('2', true);
        const before = selection.getSnapshot();
        selection.drop('3');
        expect(selection.getSnapshot(), 'the same object until something changes').toBe(before);
        selection.drop('1');
        expect(keys()).toEqual(['2']);
        selection.selectAll();
        selection.toggle('3', false);
        expect(selectionCount(selection.getSnapshot(), 40)).toBe(39);
        selection.drop('3');
        expect(selection.getSnapshot().except, 'the list shows its trash, so the record is still there').toEqual(['3']);
        show({ rows: ['1', '2'] });
        selection.drop('3');
        expect(selection.getSnapshot().except).toEqual([]);
        expect(selectionCount(selection.getSnapshot(), 39), 'every record that is left').toBe(39);
    });

    it('selects the rows between the one toggled last and a shift-click, either way', () => {
        const { selection, keys } = list({ rows: ['1', '2', '3', '4', '5'] });
        const order = ['1', '2', '3', '4', '5'];
        selection.toggle('4', true);
        selection.toggle('2', true, order);
        expect(keys()).toEqual(['4', '2', '3']);
        selection.toggle('3', false, order);
        expect(keys(), 'deselects a range too').toEqual(['4']);
        selection.toggle('5', true, ['5', '4']);
        expect(keys(), 'the row alone, once the one before it is hidden').toEqual(['4', '5']);
    });

    it('keeps the selection on another page, and the version that each selected row showed last', () => {
        const { selection, keys, show } = list({ versions: { '1': '"v1"', '2': '"v1"' } });
        selection.toggle('1', true);
        selection.toggle('3', true);
        const before = selection.getSnapshot();
        show({ versions: { '1': '"v2"', '2': '"v1"' } });
        expect(selection.getSnapshot(), 'the same object until something changes').toBe(before);
        show({ query: { ...query, page: 2 }, rows: ['4', '5'], versions: { '4': '"v7"', '5': '"v7"' } });
        selection.toggle('4', true);
        expect(keys()).toEqual(['1', '3', '4']);
        expect(selection.getSnapshot().page).toBe('some');
        expect(selection.versions()).toEqual({ '1': '"v2"', '4': '"v7"' });
    });

    it("shows every page's rows selected once every matching record is, but those deselected since", () => {
        const { selection, keys, show } = list();
        selection.selectAll();
        selection.toggle('2', false);
        expect(selection.getSnapshot()).toMatchObject({ allMatching: true, except: ['2'], page: 'some' });
        show({ query: { ...query, page: 2 }, rows: ['4', '5'] });
        expect(selection.getSnapshot().page).toBe('all');
        show({});
        expect(keys()).toEqual(['1', '3', '4', '5']);
        selection.toggle('2', true);
        expect(selection.getSnapshot().except).toEqual([]);
        selection.clear();
        expect(selection.getSnapshot()).toMatchObject({ allMatching: false, except: [], page: 'none' });
    });

    it.each([
        ['search', { search: 'rust' }],
        ['column search', { searchColumns: { email: 'example.com' } }],
        ['filter', { filters: { status: 'published' } }],
        ['tab', { tab: 'drafts' }],
    ])('clears the selection when a %s changes the records', (_, change) => {
        const { selection, keys, show } = list();
        selection.toggle('1', true);
        selection.selectAll();
        show({ query: { ...query, ...change }, rows: ['1', '4'] });
        expect(selection.getSnapshot()).toMatchObject({ allMatching: false, except: [], page: 'none' });
        expect(keys()).toEqual([]);
    });

    it('shows the selection that another part holds, which takes each change', () => {
        const onSelect = vi.fn<HeldSelection['onSelect']>();
        const { selection, keys, show } = list({ held: { selected: ['2'], onSelect } });
        expect(keys()).toEqual(['2']);
        selection.toggleRow('2');
        selection.togglePage(true);
        expect(onSelect.mock.calls).toEqual([
            [['2'], false],
            [['1', '2', '3'], true],
        ]);
        expect(keys(), 'until it changes what it holds').toEqual(['2']);
        show({ held: { selected: ['1', '2'], onSelect } });
        expect(keys()).toEqual(['1', '2']);
        show({ query: { ...query, search: 'rust' }, held: { selected: ['1', '2'], onSelect } });
        expect(keys(), 'a search keeps the choices').toEqual(['1', '2']);
    });

    it('counts every matching record but those left out, or the rows selected one by one', () => {
        const { selection } = list();
        selection.toggle('1', true);
        expect(selectionCount(selection.getSnapshot(), 340)).toBe(1);
        selection.selectAll();
        selection.toggle('2', false);
        expect(selectionCount(selection.getSnapshot(), 340)).toBe(339);
        expect(selectionCount(selection.getSnapshot(), null), 'a list that counts nothing').toBe(2);
    });
});

describe('isOfferedOnPage', () => {
    it('offers the built-in restore, delete for good and delete only while a record of the page allows them', () => {
        const kept = { '1': ['delete', 'publish'], '2': ['delete'] };
        expect(isOfferedOnPage('restore', 'restore', kept)).toBe(false);
        expect(isOfferedOnPage('force-delete', 'force-delete', kept)).toBe(false);
        expect(isOfferedOnPage('delete', 'delete', kept)).toBe(true);
        const trashed = { '3': ['restore', 'force-delete'] };
        expect(isOfferedOnPage('delete', 'delete', trashed)).toBe(false);
        expect(isOfferedOnPage('restore', 'restore', { ...kept, ...trashed })).toBe(true);
    });

    it("offers every other action, and every action on a page that lists no record's allowances", () => {
        expect(isOfferedOnPage(undefined, 'publish', { '1': [] })).toBe(true);
        expect(isOfferedOnPage('export', 'export', { '1': [] })).toBe(true);
        expect(isOfferedOnPage('restore', 'restore', {})).toBe(true);
    });
});

describe('isTypedCount', () => {
    it("takes the number with or without separators, and in the locale's digits", () => {
        for (const typed of ['1204', '1,204', '1.204', '1 204', '1\u202f204', ' 1’204 ']) {
            expect(isTypedCount(typed, 1204, 'en'), typed).toBe(true);
        }
        expect(isTypedCount('١٬٢٠٤', 1204, 'ar-EG')).toBe(true);
        for (const typed of ['', '120', '12040', 'all', '-1204']) {
            expect(isTypedCount(typed, 1204, 'en'), typed).toBe(false);
        }
    });
});
