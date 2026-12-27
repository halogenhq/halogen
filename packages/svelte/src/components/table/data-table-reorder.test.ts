// @vitest-environment jsdom
import { withRecordOrder, type Resource, type ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import type { Row } from '@tanstack/svelte-table';
import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { tick } from 'svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { DataTableReorder } from '@/components/table/data-table-reorder';
import ReorderToggle from '@/components/table/reorder-controls/reorder-toggle.svelte';
import { SortableInstructions } from '@/components/fields/sortable';
import { Table, TableCell } from '@/components/ui/table';
import type { RowStateOf } from '@/components/table/use-rows-context.svelte';
import type { ListFeatures } from '@/lib/table-features';

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const resource = {
    slug: 'categories',
    recordRouteKeyName: 'slug',
    recordTitleAttribute: 'name',
} as Resource;

const records: ResourceRecord[] = [
    { slug: 'news', name: 'News' },
    { slug: 'events', name: 'Events' },
    { slug: 'opinion', name: 'Opinion' },
];

const rows = records.map((record) => ({ id: String(record.slug), original: record })) as unknown as Row<
    ListFeatures,
    ResourceRecord
>[];

const stateOf = ((row) => ({ key: row.id, record: row.original, title: String(row.original.name) })) as RowStateOf;

async function renderRows() {
    return await render(() => [
        part(Table, null, () => [
            part(
                DataTableReorder,
                {
                    resource,
                    base: '/admin/forge/categories',
                    rows,
                    stateOf,
                    tint: (row: (typeof rows)[number]) =>
                        row.original.slug === 'news' ? 'from-muted to-muted' : undefined,
                    instructions: 'reorder-keys',
                },
                {
                    cells: (row: (typeof rows)[number]) => part(TableCell, null, () => String(row.original.name)),
                },
            ),
        ]),
        part(SortableInstructions, { id: 'reorder-keys' }),
    ]);
}

describe('DataTableReorder', () => {
    it("keeps a record's own colour, over the opaque row that moves", async () => {
        await renderRows();
        const [news, events] = screen.getAllByRole('row');
        expect([...news.classList]).toEqual(expect.arrayContaining(['bg-card', 'from-muted']));
        expect(events.classList).not.toContain('from-muted');
    });

    it('leads each row with a handle named after its record, which the keys describe', async () => {
        await renderRows();
        const handle = screen.getByRole('button', { name: 'Reorder Events' });
        expect(handle.getAttribute('aria-describedby')).toBe('reorder-keys');
        expect(screen.getAllByRole('button').map((button) => button.getAttribute('aria-label'))).toEqual([
            'Reorder News',
            'Reorder Events',
            'Reorder Opinion',
        ]);
        expect(screen.getAllByRole('row')[0].hasAttribute('data-halogen-table-row')).toBe(true);
    });

    it('sends the order of every row once a row drops, and shows it at once', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderRows();
        const handle = screen.getByRole('button', { name: 'Reorder Events' });
        await fireEvent.keyDown(handle, { key: ' ' });
        await fireEvent.keyDown(handle, { key: 'ArrowUp' });
        await fireEvent.keyDown(handle, { key: ' ' });
        await tick();
        await waitFor(() =>
            expect(post).toHaveBeenCalledWith(
                '/admin/forge/categories/reorderings',
                { keys: ['events', 'news', 'opinion'], key: 'events' },
                expect.objectContaining({ invalidateCacheTags: 'halogen:categories', preserveScroll: true }),
            ),
        );
        const { optimistic } = post.mock.calls[0][2] as { optimistic: (props: object) => unknown };
        const page = { records: { data: records, total: 3 } };
        expect(optimistic(page)).toEqual({
            records: withRecordOrder(page.records, 'slug', ['events', 'news', 'opinion']),
        });
    });
});

describe('ReorderToggle', () => {
    it('turns the rows into ones that move, and back', async () => {
        const onToggle = vi.fn();
        const { rerender } = await render(() =>
            part(ReorderToggle, { reordering: false, onToggle, inTableOrder: true }),
        );
        await fireEvent.click(screen.getByRole('button', { name: 'Reorder records' }));
        expect(onToggle).toHaveBeenCalledWith(true);
        await rerender(() => part(ReorderToggle, { reordering: true, onToggle, inTableOrder: true }));
        await fireEvent.click(screen.getByRole('button', { name: 'Finish reordering' }));
        expect(onToggle).toHaveBeenLastCalledWith(false);
    });

    it("says why it can't while a search, filter or sort leaves records or their order out", async () => {
        const onToggle = vi.fn();
        await render(() => part(ReorderToggle, { reordering: false, onToggle, inTableOrder: false }));
        const button = screen.getByRole('button', { name: 'Reorder records' });
        expect(button.getAttribute('aria-disabled')).toBe('true');
        const reason = document.getElementById(button.getAttribute('aria-describedby') ?? '');
        expect(textOf(reason)).toBe('Clear the search, filters and sort to reorder');
        await fireEvent.click(button);
        expect(onToggle).not.toHaveBeenCalled();
    });
});
