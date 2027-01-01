// @vitest-environment jsdom
import type { Column, CustomColumn, ResourceRecord } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { http } from '@inertiajs/svelte';
import { screen } from '@testing-library/svelte';
import { fireEvent, textOf } from '@/test/events';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Component } from 'svelte';
import { ColumnCell } from '@/components/columns/column-cell';
import { SelectColumnCell } from '@/components/columns/select-column';
import { render } from '@/test/render';

let cleanup = () => {};

// Draws a cell in place of the one before it, and takes the props that a reload brings it.
function show(cell: Component<any>, props: object) {
    cleanup();
    const { container, unmount, rerender: reload } = render(cell, props);
    cleanup = unmount;
    return { container, reload };
}

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

registerHalogenComponent('Minutes', () => import('@/test/minutes.svelte'));

describe('a host’s column', () => {
    const column: CustomColumn = {
        ...base,
        component: 'Minutes',
        custom: 'column',
        props: null,
        name: 'reading_time',
        label: 'Reading time',
        lazy: true,
    };

    it('holds a lazy column’s place until its row holds the value, then hands the component the value', async () => {
        const { container } = show(ColumnCell, { column, value: undefined, record: { id: 1 } });
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(textOf(container)).toBe('Loading Reading time…');
        show(ColumnCell, { column, value: 7, record: { id: 1, reading_time: 7 } });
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
        const cell = (value: string, label: string) => ({
            column,
            value,
            record: { $cells: { value: { label } } },
            write,
            optionsUrl: '/admin/posts/columns/value/options',
        });
        const { reload } = show(SelectColumnCell, cell('3', 'Rust'));
        const trigger = (description: string) => screen.getByRole('button', { name: 'Value', description });
        expect(textOf(trigger('Rust'))).toContain('Rust');
        await fireEvent.click(trigger('Rust'));
        await fireEvent.click(await screen.findByRole('option', { name: 'Go' }));
        expect(write).toHaveBeenCalledWith('5', expect.any(Function));
        // The write failed, and the row holds its first record again, which the search's results leave out.
        await reload(cell('3', 'Rust'));
        expect(textOf(trigger('Rust'))).toContain('Rust');
        // A reload renames the record, and another moves the row to a record the cell hasn't shown.
        await reload(cell('3', 'Rust in production'));
        expect(textOf(trigger('Rust in production'))).toContain('Rust in production');
        await reload(cell('8', 'Zig'));
        expect(textOf(trigger('Zig'))).toContain('Zig');
    });
});

describe('a cell whose control has not loaded', () => {
    const select = { ...base, component: 'SelectColumn' } as const;
    const edit = { url: '', optionsUrl: '', slug: 'posts', keyName: 'id', key: '1', version: () => undefined };
    const pending = (column: object, value: unknown, record: ResourceRecord = {}) =>
        textOf(show(ColumnCell, { column: { ...select, ...column } as Column, value, record, edit }).container);

    it('shows the label of its choice, whose width the control takes', async () => {
        const options = [{ value: '3', label: 'Company news' }];
        expect(pending({ options }, 3)).toBe('Company news');
        expect(pending({ options, placeholder: 'Uncategorized' }, null)).toBe('Uncategorized');
        await vi.dynamicImportSettled();
    });
});
