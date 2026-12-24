// @vitest-environment jsdom
import type { Column } from '@halogenhq/core';
import { screen, within } from '@testing-library/svelte';
import { cleanup, render } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { part } from '@/test/parts';
import { afterEach, describe, expect, it } from 'vitest';
import {
    CardsFooterSummary,
    CardsSummary,
    DataTableSummary,
    DataTableSummaryRow,
} from '@/components/table/data-table-summary';
import type { SummaryCell } from '@/components/table/data-table-summary/summaries';
import { Table, TableBody } from '@/components/ui/table';

afterEach(cleanup);

const base = { sortable: false, searchable: false, toggleable: false };

const schemaColumns = new Map<string, Column>([
    ['title', { ...base, component: 'TextColumn', name: 'title', label: 'Title' } as Column],
    [
        'fee',
        {
            ...base,
            component: 'TextColumn',
            name: 'fee',
            label: 'Fee',
            numeric: { currency: 'USD' },
            summarizers: [{ kind: 'sum', label: 'Total fees' }, { kind: 'average' }],
        } as Column,
    ],
]);

const cells = [
    { id: '_select', props: {} },
    { id: 'title', props: {} },
    { id: 'fee', props: { class: 'text-end' } },
] as SummaryCell[];

describe('DataTableSummary', () => {
    it('stands the counts of an icon column on the line of their label, each icon on the middle of its count', async () => {
        const status = {
            ...base,
            component: 'IconColumn',
            name: 'status',
            label: 'Status',
            icons: [{ value: 'live', icon: 'check' }],
            summarizers: [{ kind: 'count', icons: true, label: 'Posts' }],
        } as unknown as Column;
        const { container } = await render(() =>
            part(CardsSummary, {
                columns: [status],
                heading: 'All posts',
                values: { status: { count: 2, icons: [{ value: 'live', count: 2 }] } },
            }),
        );
        const count = within(container).getByText('2').parentElement!;
        expect(count.classList).toContain('items-baseline');
        expect(count.parentElement!.classList).toContain('items-baseline');
        expect(count.firstElementChild!.classList).toContain('self-center');
    });

    it("heads the page's row and all the records' across the columns before the first summarized one", async () => {
        await render(() =>
            part(Table, null, () => [
                part(DataTableSummary, {
                    cells,
                    schemaColumns,
                    label: 'posts',
                    summaries: {
                        page: { fee: { sum: 1250.5, average: 1250.5 } },
                        all: { fee: { sum: '3750.50', average: '1875.25' } },
                    },
                }),
            ]),
        );
        const page = screen.getByRole<HTMLTableCellElement>('rowheader', { name: 'This page' });
        expect(page.getAttribute('colspan')).toBe('1');
        expect(page.cellIndex, 'the selection’s cell stays empty').toBe(1);
        expect(page.classList, 'where the titles start').toContain('px-(--cell-padding)');
        const all = screen.getByRole('rowheader', { name: 'All posts' }).closest('tr') as HTMLElement;
        expect(within(all).getByText('Total fees')).toBeTruthy();
        expect(within(all).getByText('$3,750.50')).toBeTruthy();
        expect(within(all).getByText('Average')).toBeTruthy();
        expect(within(all).getByText('$1,875.25')).toBeTruthy();
        expect(within(all).getByText('$3,750.50').closest('td')?.className).toContain('text-end');
    });

    it("heads the row in the first column's own cell when that column summarizes, apart from the selection's", async () => {
        await render(() =>
            part(Table, null, () => [
                part(DataTableSummary, {
                    cells: [cells[0], cells[2]],
                    schemaColumns,
                    label: 'posts',
                    summaries: { all: { fee: { sum: '3750.50', average: '1875.25' } } },
                }),
            ]),
        );
        const all = screen.getByRole<HTMLTableCellElement>('rowheader', { name: 'All posts' });
        expect(all.cellIndex).toBe(1);
        expect(all.classList, 'clear of the row’s lines').toContain('py-2');
        expect(within(all).getByText('$3,750.50')).toBeTruthy();
        expect(textOf(all.previousElementSibling)).toBe('');
    });

    it("leaves out the page's row when the list has one page", async () => {
        await render(() =>
            part(Table, null, () => [
                part(DataTableSummary, {
                    cells,
                    schemaColumns,
                    label: 'posts',
                    summaries: { all: { fee: { sum: null, average: null } } },
                }),
            ]),
        );
        expect(screen.queryByRole('rowheader', { name: 'This page' })).toBeNull();
        expect(screen.getAllByText('None')).toHaveLength(2);
    });

    it("labels the records' summaries before they come", async () => {
        await render(() =>
            part(Table, null, () => [part(DataTableSummary, { cells, schemaColumns, label: 'posts', summaries: {} })]),
        );
        const all = screen.getByRole('rowheader', { name: 'All posts' }).closest('tr') as HTMLElement;
        expect(all.getAttribute('aria-busy')).toBe('true');
        expect(within(all).getByText('Total fees')).toBeTruthy();
        expect(within(all).queryByText('None')).toBeNull();
    });

    it("heads a group's row by its title", async () => {
        await render(() =>
            part(Table, null, () => [
                part(TableBody, null, () => [
                    part(DataTableSummaryRow, {
                        cells,
                        schemaColumns,
                        heading: 'Published',
                        values: { fee: { sum: 1250.5, average: 1250.5 } },
                    }),
                ]),
            ]),
        );
        const row = screen.getByRole('rowheader', { name: 'Published' }).closest('tr') as HTMLElement;
        expect(within(row).getAllByText('$1,250.50')).toHaveLength(2);
    });
});

describe('CardsSummary', () => {
    const columns = [...schemaColumns.values()];

    it("names each value by its own label, or by its column's beside its kind, under what it sums up", async () => {
        await render(() =>
            part(CardsSummary, { columns, heading: 'Published', values: { fee: { sum: 1250.5, average: 625.25 } } }),
        );
        const summary = screen.getByRole('region', { name: 'Published' });
        const terms = within(summary)
            .getAllByRole('term')
            .map((term) => textOf(term));
        expect(terms).toEqual(['Total fees', 'Fee (Average)']);
        expect(within(summary).getByText('$1,250.50')).toBeTruthy();
        expect(within(summary).getByText('$625.25')).toBeTruthy();
    });

    it('shows nothing for columns that summarize no value', async () => {
        const { container } = await render(() =>
            part(CardsSummary, { columns: [schemaColumns.get('title')!], heading: 'Published', values: {} }),
        );
        expect(container.childElementCount).toBe(0);
    });

    it("sums up the page's cards and all the records', which wait under their terms until they come", async () => {
        await render(() =>
            part(CardsFooterSummary, {
                columns,
                label: 'posts',
                summaries: { page: { fee: { sum: 10, average: 5 } } },
            }),
        );
        expect(screen.getByRole('region', { name: 'This page' }).getAttribute('aria-busy')).toBeNull();
        const all = screen.getByRole('region', { name: 'All posts' });
        expect(all.getAttribute('aria-busy')).toBe('true');
        expect(within(all).getByText('Total fees')).toBeTruthy();
    });
});

describe("an icon column's count", () => {
    const published = {
        ...base,
        component: 'IconColumn',
        name: 'published',
        label: 'Published',
        boolean: true,
        labels: [
            { value: true, label: 'Live' },
            { value: false, label: 'Not live' },
        ],
        summarizers: [{ kind: 'count', icons: true }],
    } as Column;
    const values = {
        published: {
            count: 3,
            icons: [
                { value: true, count: 2 },
                { value: false, count: 1 },
            ],
        },
    };

    it('shows each icon beside its count, named by its value', async () => {
        await render(() =>
            part(Table, null, () => [
                part(TableBody, null, () => [
                    part(DataTableSummaryRow, {
                        cells: [{ id: 'published', props: {} }] as SummaryCell[],
                        schemaColumns: new Map([['published', published]]),
                        heading: 'All posts',
                        values,
                    }),
                ]),
            ]),
        );
        const live = screen.getByRole('img', { name: 'Live' }).closest('.gap-1') as HTMLElement;
        expect(within(live).getByText('2')).toBeTruthy();
        expect(screen.getByRole('img', { name: 'Not live' })).toBeTruthy();
        expect(screen.queryByText('3')).toBeNull();
    });

    it('shows them on the cards too', async () => {
        await render(() => part(CardsSummary, { columns: [published], heading: 'All posts', values }));
        const summary = screen.getByRole('region', { name: 'All posts' });
        expect(textOf(within(summary).getByRole('term'))).toBe('Published (Count)');
        expect(within(summary).getByRole('img', { name: 'Not live' })).toBeTruthy();
    });
});
