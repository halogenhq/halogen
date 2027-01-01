// @vitest-environment jsdom
import type { Column, Resource, ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen, waitFor } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { english } from '@/test/catalog';
import { DataTable } from '@/components/table/data-table';

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { path: '/admin', locale: 'en', catalogUrl: english, timezone: 'UTC' }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const text = (name: string, label: string, more: object = {}) =>
    ({ component: 'TextColumn', name, label, sortable: false, toggleable: false, ...more }) as unknown as Column;

const records: ResourceRecord[] = [
    { id: 1, title: 'Rust in production', stage: 'draft', author: 'Ada Obi', published_at: '2020-12-13', reads: 40 },
];

function renderBoard(columns: Column[], props: Partial<ComponentProps<typeof DataTable>> = {}) {
    const resource = {
        version: 1,
        slug: 'posts',
        modelLabel: 'post',
        pluralModelLabel: 'posts',
        navigationLabel: 'Posts',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        table: {
            board: { column: 'stage' },
            columns: [text('title', 'Title'), ...columns],
            filters: [],
            filtersLayout: 'dropdown',
            recordActions: [{ type: 'action', name: 'publish', label: 'Publish' }],
            toolbarActions: [],
            headerActions: [],
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
        },
    } as unknown as Resource;
    const board = (data: ResourceRecord[]) => (
        <DataTable
            resource={resource}
            records={{ data, per_page: 10, total: 1 } as never}
            boardColumns={[
                { value: 'draft', label: 'Draft', total: 1 },
                { value: 'ready', label: 'Ready', total: 0 },
            ]}
            can={{ '1': ['view', 'update'] }}
            recordActions={{ '1': { publish: {} } }}
            query={
                {
                    search: null,
                    searchColumns: {},
                    sort: [],
                    group: null,
                    perPage: 10,
                    filters: {},
                    layout: 'board',
                } as never
            }
            {...props}
        />
    );
    const { rerender } = render(board(records));
    return (data: ResourceRecord[]) => rerender(board(data));
}

describe('DataTableBoard', () => {
    it('hands the focus of a card that leaves the list to the one that takes its place, or to the last', async () => {
        const [first, second, third] = ['First', 'Second', 'Third'].map((title, at) => ({
            ...records[0],
            id: at + 1,
            title,
        }));
        const show = renderBoard([], { can: { '1': ['view'], '2': ['view'], '3': ['view'] } });
        show([first, second, third]);
        (await screen.findByRole('link', { name: 'Second' })).focus();
        show([first, third]);
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('row', { name: 'Third' })));
        show([first]);
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('row', { name: 'First' })));
    });
});
