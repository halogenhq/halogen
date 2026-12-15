// @vitest-environment jsdom
import type { ResourceRecord, TableQuery } from '@halogenhq/core';
import { useTable } from '@tanstack/react-table';
import { act, cleanup, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { listFeatures } from '@/lib/table-features';

afterEach(cleanup);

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

const page = (...ids: string[]): ResourceRecord[] => ids.map((id) => ({ id }));

// A record whose key starts with `no` can't be selected.
function renderSelection(query: TableQuery, data = page('1', '2', '3')) {
    let renders = 0;
    const hook = renderHook(
        ({ query, data }) => {
            renders++;
            const table = useTable(
                {
                    features: listFeatures,
                    columns: [],
                    data,
                    getRowId: (record) => String(record.id),
                    enableRowSelection: (row) => !row.id.startsWith('no'),
                },
                () => null,
            );
            return { ...useBulkSelection(table, query), table };
        },
        { initialProps: { query, data } },
    );
    return {
        ...hook,
        keys: () => Object.keys(hook.result.current.table.atoms.rowSelection.get()),
        renders: () => renders,
    };
}

describe('useBulkSelection', () => {
    it('selects and deselects a record without rendering the list', () => {
        const { result, keys, renders } = renderSelection(query);
        const before = renders();
        act(() => result.current.toggle('1', true, false));
        act(() => result.current.toggle('3', true, false));
        expect(keys()).toEqual(['1', '3']);
        act(() => result.current.toggleRow('1'));
        expect(keys()).toEqual(['3']);
        expect(renders()).toBe(before);
    });

    it('selects the rows between the one clicked last and a shift-click, but those that no action may run on', () => {
        const { result, keys } = renderSelection(query, page('1', 'no-2', '3', '4'));
        act(() => result.current.toggle('1', true, false));
        act(() => result.current.toggleRow('no-2'));
        act(() => result.current.toggle('3', true, true));
        expect(keys()).toEqual(['1', '3']);
        act(() => result.current.togglePage(true));
        expect(keys()).toEqual(['1', '3', '4']);
        act(() => result.current.togglePage(false));
        expect(keys()).toEqual([]);
    });

    it('keeps the selection on another page of the same records', () => {
        const { result, rerender, keys } = renderSelection(query);
        act(() => result.current.toggle('1', true, false));
        rerender({ query: { ...query, page: 2 }, data: page('4', '5') });
        expect(keys()).toEqual(['1']);
    });

    it("shows every page's rows selected once every matching record is, but those deselected since", () => {
        const { result, rerender, keys } = renderSelection(query);
        act(() => result.current.selectAll());
        act(() => result.current.toggle('2', false, false));
        expect(result.current.except).toEqual(['2']);
        rerender({ query: { ...query, page: 2 }, data: page('4', '5') });
        expect(keys()).toEqual(['1', '3', '4', '5']);
        rerender({ query, data: page('1', '2', '3') });
        expect(keys()).toEqual(['1', '3', '4', '5']);
        expect(result.current.allMatching).toBe(true);
    });

    it.each([
        ['search', { search: 'rust' }],
        ['column search', { searchColumns: { email: 'example.com' } }],
        ['filter', { filters: { status: 'published' } }],
    ])('clears the selection when a %s changes the records', (_, change) => {
        const { result, rerender, keys } = renderSelection(query);
        act(() => result.current.toggle('1', true, false));
        act(() => result.current.selectAll());
        rerender({ query: { ...query, ...change }, data: page('2', '4') });
        expect(result.current.allMatching).toBe(false);
        expect(result.current.except).toEqual([]);
        expect(keys()).toEqual([]);
    });
});
