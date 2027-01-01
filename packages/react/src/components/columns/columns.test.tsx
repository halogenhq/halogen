// @vitest-environment jsdom
import { type Column, type CustomColumn, type CustomColumnProps, type ResourceRecord } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { http } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ColumnCell } from '@/components/columns/column-cell';
import { SelectColumnCell } from '@/components/columns/select-column';
afterEach(cleanup);

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

registerHalogenComponent('ReadingTime', () =>
    Promise.resolve({ default: ({ value }: CustomColumnProps<null, number>) => <span>{`${value} min`}</span> }),
);

describe('a host’s column', () => {
    const column: CustomColumn = {
        ...base,
        component: 'ReadingTime',
        custom: 'column',
        props: null,
        name: 'reading_time',
        label: 'Reading time',
        lazy: true,
    };

    it('holds a lazy column’s place until its row holds the value, then hands the component the value', async () => {
        const { container } = render(<ColumnCell column={column} value={undefined} record={{ id: 1 }} />);
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(container.textContent).toBe('Loading Reading time…');
        cleanup();
        render(<ColumnCell column={column} value={7} record={{ id: 1, reading_time: 7 }} />);
        expect(await screen.findByText('7 min')).toBeTruthy();
    });
});

describe('SelectColumnCell', () => {
    afterEach(() => vi.restoreAllMocks());

    it('names a related record after a failed write and a reload, though the search left it out', async () => {
        const request = vi.fn(async () => ({ data: JSON.stringify([{ value: '5', label: 'Go' }]) }));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const write = vi.fn();
        const column = { ...base, relationship: { titleAttribute: 'name' } };
        const cell = (value: string, label: string) => (
            <SelectColumnCell
                column={column}
                value={value}
                record={{ $cells: { value: { label } } }}
                write={write}
                optionsUrl="/admin/posts/columns/value/options"
            />
        );
        const { rerender } = render(cell('3', 'Rust'));
        const trigger = (description: string) => screen.getByRole('button', { name: 'Value', description });
        expect(trigger('Rust').textContent).toContain('Rust');
        fireEvent.click(trigger('Rust'));
        fireEvent.click(await screen.findByRole('option', { name: 'Go' }));
        expect(write).toHaveBeenCalledWith('5', expect.any(Function));
        // The write failed, and the row holds its first record again, which the search's results leave out.
        rerender(cell('3', 'Rust'));
        expect(trigger('Rust').textContent).toContain('Rust');
        // A reload renames the record, and another moves the row to a record the cell hasn't shown.
        rerender(cell('3', 'Rust in production'));
        expect(trigger('Rust in production').textContent).toContain('Rust in production');
        rerender(cell('8', 'Zig'));
        expect(trigger('Zig').textContent).toContain('Zig');
    });
});

describe('a cell whose control has not loaded', () => {
    const select = { ...base, component: 'SelectColumn' } as const;
    const edit = { url: '', optionsUrl: '', slug: 'posts', keyName: 'id', key: '1', version: () => undefined };
    const pending = (column: object, value: unknown, record: ResourceRecord = {}) =>
        render(<ColumnCell column={{ ...select, ...column } as Column} value={value} record={record} edit={edit} />)
            .container.textContent;

    it('shows the label of its choice, whose width the control takes', async () => {
        const options = [{ value: '3', label: 'Company news' }];
        expect(pending({ options }, 3)).toBe('Company news');
        cleanup();
        expect(pending({ options, placeholder: 'Uncategorized' }, null)).toBe('Uncategorized');
        await act(() => vi.dynamicImportSettled());
    });
});
