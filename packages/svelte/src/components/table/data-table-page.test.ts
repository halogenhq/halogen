// @vitest-environment jsdom
import type { RecordAbilities, Records, Resource, ResourceRecord, TableQuery } from '@halogenhq/core';
import { screen } from '@testing-library/svelte';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import DataTable from '@/components/table/data-table.svelte';
import type { DataTableProps } from '@/components/table/data-table-props';
import { act, box, cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';

const column = (name: string, given: object = {}) => ({ component: 'TextColumn', name, label: name, ...given });
const action = (name: string) => ({ type: 'action', name, label: name, requiresConfirmation: false });

const resource = (table: object) =>
    ({
        version: 1,
        slug: 'posts',
        modelLabel: 'post',
        pluralModelLabel: 'posts',
        navigationLabel: 'Posts',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        table: {
            columns: [
                column('title', { card: 'title' }),
                column('body', { tooltip: 'x', lineClamp: 2, card: 'meta' }),
                column('status', { badge: true, card: 'badge' }),
            ],
            filters: [],
            filtersLayout: 'dropdown',
            recordActions: [{ ...action('edit'), isBuiltin: true }, action('publish')],
            toolbarActions: [
                { ...action('delete'), isBuiltin: true },
                { ...action('sync'), resourceAction: true },
            ],
            headerActions: [],
            paginationPageOptions: [2],
            defaultPaginationPageOption: 2,
            ...table,
        },
    }) as unknown as Resource;

const query = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 2,
    filters: {},
    tab: null,
};

function pageOf(number: number): Partial<DataTableProps> {
    const data = [number * 2 - 1, number * 2].map(
        (id) => ({ id, title: `Post ${id}`, body: `Body ${id}`, status: 'draft' }) as ResourceRecord,
    );
    const each = <T>(value: T) => Object.fromEntries(data.map(({ id }) => [String(id), value]));
    return {
        records: {
            data,
            current_page: number,
            last_page: 2,
            per_page: 2,
            total: 4,
            from: 1,
            to: 2,
            links: [],
        } as unknown as Records,
        can: each(['view', 'update']) as RecordAbilities,
        recordActions: each({ edit: {}, publish: {} }),
        bulkActions: each(['delete']),
        query: { ...query, page: number } as TableQuery,
    };
}

beforeEach(() => showPage('/admin/posts', { panel: { path: '/admin' } }));
afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const layouts = {
    table: {},
    cards: {},
    groups: { groups: [{ name: 'status', label: 'Status', collapsible: true }] },
    board: { board: { column: 'status' } },
};

// What a row that leaves reads is still there until the row is gone.
it.each(['table', 'cards', 'groups', 'board'] as const)('draws another page of rows in the %s', async (layout) => {
    if (layout === 'cards') vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
    const shown = box(1);
    const chosen = {
        table: {},
        cards: {},
        groups: { group: { name: 'status', descending: false } },
        board: { layout: 'board' },
    }[layout];
    await render(() => {
        const page = pageOf(shown.current);
        return part(DataTable, {
            resource: resource(layouts[layout]),
            ...page,
            query: { ...page.query, ...chosen } as TableQuery,
            groups: layout === 'groups' ? [{ key: 'draft', title: 'Draft', start: 0, count: 2 }] : undefined,
            boardColumns: layout === 'board' ? [{ value: 'draft', label: 'Draft', total: 4 }] : undefined,
            toolbarStates: shown.current === 1 ? { sync: {} } : {},
        });
    });
    await screen.findByText('Post 1');
    if (layout !== 'cards') await screen.findByRole('button', { name: 'sync' });
    for (const page of [2, 1, 2]) {
        await act(() => (shown.current = page));
        expect(await screen.findByText(`Post ${page * 2}`)).toBeTruthy();
        expect(screen.queryByText(`Post ${(3 - page) * 2}`)).toBeNull();
    }
});

it.each(['table', 'cards'] as const)('takes the presses of a finger on the %s itself', async (layout) => {
    if (layout === 'cards') vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
    const listen = vi.spyOn(EventTarget.prototype, 'addEventListener');
    await render(() => part(DataTable, { resource: resource({}), ...pageOf(1) } as never));
    const row = (await screen.findByText('Post 1')).closest('[data-record-row]');
    const heard = listen.mock.calls.filter((_, call) => listen.mock.contexts[call] === row).map(([type]) => type);
    expect(heard).toEqual(expect.arrayContaining(['mousedown', 'mouseup', 'click']));
});
