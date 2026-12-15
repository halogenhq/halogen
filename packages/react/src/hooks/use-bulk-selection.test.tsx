// @vitest-environment jsdom
import type { TableQuery } from '@halogenhq/core';
import { act, cleanup, renderHook } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { useBulkSelection } from '@/hooks/use-bulk-selection';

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

function selected(query: TableQuery) {
    const hook = renderHook(({ query }) => useBulkSelection(query, ['1', '2']), { initialProps: { query } });
    act(() => hook.result.current.toggle('1', true, false));
    act(() => hook.result.current.selectAll());
    return hook;
}

describe('useBulkSelection', () => {
    it('keeps the selection on another page of the same records', () => {
        const hook = selected(query);
        hook.rerender({ query: { ...query, page: 2 } });
        expect(hook.result.current.selection).toEqual({ all: true, except: [] });
    });

    it.each([
        ['search', { search: 'rust' }],
        ['column search', { searchColumns: { email: 'example.com' } }],
        ['filter', { filters: { status: 'published' } }],
    ])('clears the selection when a %s changes the records', (_, change) => {
        const hook = selected(query);
        hook.rerender({ query: { ...query, ...change } });
        expect(hook.result.current.allMatching).toBe(false);
        expect(hook.result.current.selection).toEqual({ keys: [] });
    });
});
