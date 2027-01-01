// @vitest-environment jsdom
import type { Column, Resource, ResourceRecord } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import DataTable from '@/components/table/data-table.svelte';
import type { DataTableProps } from '@/components/table/data-table-props';

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin' } });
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

async function renderBoard(columns: Column[], props: Partial<DataTableProps> = {}) {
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
    const board = (data: ResourceRecord[]) =>
        part(DataTable, {
            resource,
            records: { data, per_page: 10, total: 1 } as never,
            boardColumns: [
                { value: 'draft', label: 'Draft', total: 1 },
                { value: 'ready', label: 'Ready', total: 0 },
            ],
            can: { '1': ['view', 'update'] },
            recordActions: { '1': { publish: {} } },
            query: {
                search: null,
                searchColumns: {},
                sort: [],
                group: null,
                perPage: 10,
                filters: {},
                layout: 'board',
            } as never,
            ...props,
        });
    const { rerender } = await render(() => board(records));
    return async (data: ResourceRecord[]) => await rerender(() => board(data));
}

describe('DataTableBoard', () => {
    it('hands the focus of a card that leaves the list to the one that takes its place, or to the last', async () => {
        const [first, second, third] = ['First', 'Second', 'Third'].map((title, at) => ({
            ...records[0],
            id: at + 1,
            title,
        }));
        const show = await renderBoard([], { can: { '1': ['view'], '2': ['view'], '3': ['view'] } });
        await show([first, second, third]);
        (await screen.findByRole('link', { name: 'Second' })).focus();
        await show([first, third]);
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('row', { name: 'Third' })));
        await show([first]);
        await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('row', { name: 'First' })));
    });

    it('keeps the focus on a card that the server puts in another place', async () => {
        const [first, second] = ['First', 'Second'].map((title, at) => ({ ...records[0], id: at + 1, title }));
        const show = await renderBoard([], { can: { '1': ['view'], '2': ['view'] } });
        for (const title of ['First', 'Second']) {
            await show([first, second]);
            const link = await screen.findByRole('link', { name: title });
            link.focus();
            await show([second, first]);
            await waitFor(() => expect(document.activeElement).toBe(link));
        }
    });
});
