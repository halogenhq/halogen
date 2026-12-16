// @vitest-environment jsdom
import type { Column } from '@halogenhq/core';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { DataTableSummary, DataTableSummaryRow } from '@/components/table/data-table-summary';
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
    { id: 'fee', props: { className: 'text-end' } },
];

describe('DataTableSummary', () => {
    it("heads the page's row and all the records' across the columns before the first summarized one", () => {
        render(
            <Table>
                <DataTableSummary
                    cells={cells}
                    schemaColumns={schemaColumns}
                    label="posts"
                    summaries={{
                        page: { fee: { sum: 1250.5, average: 1250.5 } },
                        all: { fee: { sum: '3750.50', average: '1875.25' } },
                    }}
                />
            </Table>,
        );
        const page = screen.getByRole('rowheader', { name: 'This page' });
        expect(page.getAttribute('colspan')).toBe('2');
        const all = screen.getByRole('rowheader', { name: 'All posts' }).closest('tr') as HTMLElement;
        expect(within(all).getByText('Total fees')).toBeTruthy();
        expect(within(all).getByText('$3,750.50')).toBeTruthy();
        expect(within(all).getByText('Average')).toBeTruthy();
        expect(within(all).getByText('$1,875.25')).toBeTruthy();
        expect(within(all).getByText('$3,750.50').closest('td')?.className).toContain('text-end');
    });

    it("leaves out the page's row when the list has one page", () => {
        render(
            <Table>
                <DataTableSummary
                    cells={cells}
                    schemaColumns={schemaColumns}
                    label="posts"
                    summaries={{ all: { fee: { sum: null, average: null } } }}
                />
            </Table>,
        );
        expect(screen.queryByRole('rowheader', { name: 'This page' })).toBeNull();
        expect(screen.getAllByText('None')).toHaveLength(2);
    });

    it("labels the records' summaries before they come", () => {
        render(
            <Table>
                <DataTableSummary cells={cells} schemaColumns={schemaColumns} label="posts" summaries={{}} />
            </Table>,
        );
        const all = screen.getByRole('rowheader', { name: 'All posts' }).closest('tr') as HTMLElement;
        expect(all.getAttribute('aria-busy')).toBe('true');
        expect(within(all).getByText('Total fees')).toBeTruthy();
        expect(within(all).queryByText('None')).toBeNull();
    });

    it("heads a group's row by its title", () => {
        render(
            <Table>
                <TableBody>
                    <DataTableSummaryRow
                        cells={cells}
                        schemaColumns={schemaColumns}
                        heading="Published"
                        values={{ fee: { sum: 1250.5, average: 1250.5 } }}
                    />
                </TableBody>
            </Table>,
        );
        const row = screen.getByRole('rowheader', { name: 'Published' }).closest('tr') as HTMLElement;
        expect(within(row).getAllByText('$1,250.50')).toHaveLength(2);
    });
});
