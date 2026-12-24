// @vitest-environment jsdom
import type { Column, Resource, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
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
    it('labels only the facts that say nothing of themselves', async () => {
        await renderBoard([
            text('author', 'Author', { card: 'meta' }),
            text('published_at', 'Published', { card: 'meta', format: 'date' }),
            text('reads', 'Reads', { card: 'meta', numeric: {} }),
        ]);
        expect((await screen.findByText('Author', { selector: 'dt' })).className).toBe('sr-only');
        expect(screen.getByText('Published', { selector: 'dt' }).className).toBe('sr-only');
        expect(screen.getByText('Reads', { selector: 'dt' }).className).not.toContain('sr-only');
        expect(screen.getAllByText('Dec 13, 2020')).toHaveLength(2);
    });

    it('labels two facts of a kind', async () => {
        await renderBoard([
            text('author', 'Author', { card: 'meta' }),
            text('title', 'Editor', { name: 'editor', card: 'meta' }),
        ]);
        expect((await screen.findByText('Author', { selector: 'dt' })).className).not.toContain('sr-only');
    });

    it('leads the line under the title with a swatch, and leaves the only text of the facts without a label', async () => {
        const category = { component: 'SelectColumn', name: 'category_id', label: 'Category', card: 'meta' };
        const options = [{ value: '1', label: 'News' }];
        const swatch = { category_id: { color: 'info' as const } };
        const show = await renderBoard(
            [
                text('excerpt', 'Excerpt', { card: 'description' }),
                text('author', 'Author', { card: 'meta' }),
                { ...category, options } as unknown as Column,
            ],
            { can: { '1': ['view'] } },
        );
        await show([{ ...records[0], excerpt: 'What changed', category_id: '1', $cells: swatch }]);
        const excerpt = (await screen.findByText('What changed')).closest('[data-column]')!;
        expect(excerpt.previousElementSibling?.getAttribute('data-column')).toBe('category_id');
        expect(screen.getByText('Author', { selector: 'dt' }).className).toBe('sr-only');
    });

    it("holds a card's actions and its columns in its menu, whose choice writes as a drop does", async () => {
        const patch = vi.spyOn(router, 'patch').mockImplementation(() => {});
        await renderBoard([]);
        await fireEvent.click(await screen.findByRole('button', { name: 'Open actions for Rust in production' }));
        expect(await screen.findByRole('menuitem', { name: 'Publish' })).toBeTruthy();
        const move = screen.getByRole('menuitem', { name: 'Move to' });
        expect(move.closest('[role=group]')).not.toBeNull();
        await fireEvent.click(move);
        const present = await screen.findByRole('menuitemradio', { name: 'Draft', checked: true });
        expect(within(present.parentElement!).getAllByRole('menuitemradio')).toHaveLength(2);
        await fireEvent.click(screen.getByRole('menuitemradio', { name: 'Ready' }));
        await waitFor(() =>
            expect(patch).toHaveBeenCalledWith(
                '/admin/posts/1/columns/stage',
                expect.objectContaining({ value: 'ready' }),
                expect.objectContaining({ optimistic: expect.any(Function) }),
            ),
        );
    });

    it('says so in the toast of its save when a moved card leaves the list', async () => {
        const answered = vi.fn();
        vi.spyOn(router, 'patch').mockImplementation((_url, _data, options) => {
            const boardColumns = [{ value: 'ready', label: 'Ready', total: 0 }];
            const flash = { toasts: [{ status: 'success', title: 'Post saved', body: 'Rust in production' }] };
            options?.onBeforeUpdate?.({ props: { records: { data: [] }, boardColumns }, flash } as never);
            answered(flash);
        });
        await renderBoard([]);
        await fireEvent.click(await screen.findByRole('button', { name: 'Open actions for Rust in production' }));
        await fireEvent.click(await screen.findByRole('menuitem', { name: 'Move to' }));
        await fireEvent.click(await screen.findByRole('menuitemradio', { name: 'Ready' }));
        await waitFor(() =>
            expect(answered).toHaveBeenCalledWith({
                toasts: [
                    {
                        status: 'success',
                        title: 'Post saved',
                        body: 'Rust in production moved to Ready, hidden by the current filters',
                    },
                ],
            }),
        );
    });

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

    it('names a card by its record, describes it by its facts, and counts the cards of its column', async () => {
        await renderBoard([text('author', 'Author', { card: 'meta' })]);
        const card = await screen.findByRole('row', { name: 'Rust in production', description: 'Author Ada Obi' });
        expect(card.getAttribute('aria-rowindex')).toBe('1');
        const column = screen.getByRole('grid', { name: 'Draft' });
        expect(column.contains(card)).toBe(true);
        expect(column.getAttribute('aria-rowcount')).toBe('1');
        expect(within(screen.getByRole('grid', { name: 'Ready' })).queryAllByRole('row')).toEqual([]);
    });

    it('offers no move to a user who may not change the record', async () => {
        await renderBoard([], { can: { '1': ['view'] } });
        await fireEvent.click(await screen.findByRole('button', { name: 'Open actions for Rust in production' }));
        expect(await screen.findByRole('menuitem', { name: 'Publish' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Move to' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Move Rust in production' })).toBeNull();
    });
});
