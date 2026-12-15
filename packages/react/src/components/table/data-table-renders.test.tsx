// @vitest-environment jsdom
import type { Records, Resource, TableQuery } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { DataTable } from '@/components/table/data-table';

const renders = vi.hoisted(() => ({ cells: 0 }));

// Every schema cell draws through `ColumnCell`, which counts its renders here.
vi.mock('@/components/columns/column-cell', async (original) => {
    const actual = await original<typeof import('@/components/columns/column-cell')>();
    const { createElement } = await import('react');
    return {
        ...actual,
        ColumnCell: (props: Parameters<typeof actual.ColumnCell>[0]) => {
            renders.cells++;
            return createElement(actual.ColumnCell, props);
        },
    };
});

const column = (name: string, label: string) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: true,
    toggleable: false,
});

const resource = {
    version: 1,
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    navigationLabel: 'Posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    table: {
        columns: [column('title', 'Title'), column('status', 'Status')],
        filters: [],
        filtersLayout: 'dropdown',
        recordActions: [],
        toolbarActions: [],
        headerActions: [],
        paginationPageOptions: [10],
        defaultPaginationPageOption: 10,
        searchable: true,
    },
} as unknown as Resource;

const records = {
    data: [
        { id: 1, title: 'Rust in production', status: 'published' },
        { id: 2, title: 'Draft: async traits', status: 'draft' },
    ],
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: 2,
    from: 1,
    to: 2,
    links: [],
} as unknown as Records;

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

beforeEach(() => {
    renders.cells = 0;
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { path: '/admin', locale: 'en', timezone: 'UTC' }, auth: { user: null }, translations },
    } as unknown as ReturnType<typeof usePage>);
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe("a list's search", () => {
    it('renders no row as the user types, and searches once the input is still', async () => {
        vi.useFakeTimers();
        render(
            <DataTable resource={resource} records={records} can={{ '1': ['view'], '2': ['view'] }} query={query} />,
        );
        // The lazy parts of the toolbar settle first.
        await act(async () => {});
        const drawn = renders.cells;
        expect(drawn).toBeGreaterThan(0);
        const search = screen.getByRole<HTMLInputElement>('textbox', { name: translations['table.search'] });
        for (const typed of ['r', 'ru', 'rust']) fireEvent.input(search, { target: { value: typed } });
        expect(search.value).toBe('rust');
        expect(renders.cells, 'no cell renders on a keystroke').toBe(drawn);
        expect(router.get).not.toHaveBeenCalled();
        await act(async () => {
            vi.advanceTimersByTime(500);
        });
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ search: 'rust' });
    });
});
