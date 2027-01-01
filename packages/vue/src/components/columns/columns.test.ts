// @vitest-environment jsdom
import type { Column, CustomColumn, CustomColumnProps, ResourceRecord } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { http } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick, shallowReactive, type Component, type DefineComponent, type Slots } from 'vue';
import { ColumnCell } from '@/components/columns/column-cell';
import { SelectColumnCell } from '@/components/columns/select-column';
import { render } from '@/test/render';

let cleanup = () => {};

// Draws a cell in place of the one before it, and takes the props that a reload brings it.
function show(cell: Component, props: object, slots?: object) {
    cleanup();
    const given = shallowReactive({ ...props });
    const { container, unmount } = render(() => () => h(cell as DefineComponent, { ...given }, slots as Slots));
    cleanup = unmount;
    const reload = (next: object) => {
        Object.assign(given, next);
        return nextTick();
    };
    return { container, reload };
}

const base = { name: 'value', label: 'Value', sortable: false, searchable: false, toggleable: false };

registerHalogenComponent('ReadingTime', () =>
    Promise.resolve({ default: ({ value }: CustomColumnProps<null, number>) => h('span', `${value} min`) }),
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
        const { container } = show(ColumnCell, { column, value: undefined, record: { id: 1 } });
        expect(container.querySelector('[data-slot="skeleton"]')).not.toBeNull();
        expect(container.textContent).toBe('Loading Reading time…');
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
        expect(trigger('Rust').textContent).toContain('Rust');
        await fireEvent.click(trigger('Rust'));
        await fireEvent.click(await screen.findByRole('option', { name: 'Go' }));
        expect(write).toHaveBeenCalledWith('5', expect.any(Function));
        // The write failed, and the row holds its first record again, which the search's results leave out.
        await reload(cell('3', 'Rust'));
        expect(trigger('Rust').textContent).toContain('Rust');
        // A reload renames the record, and another moves the row to a record the cell hasn't shown.
        await reload(cell('3', 'Rust in production'));
        expect(trigger('Rust in production').textContent).toContain('Rust in production');
        await reload(cell('8', 'Zig'));
        expect(trigger('Zig').textContent).toContain('Zig');
    });
});

describe('a cell whose control has not loaded', () => {
    const select = { ...base, component: 'SelectColumn' } as const;
    const edit = { url: '', optionsUrl: '', slug: 'posts', keyName: 'id', key: '1', version: () => undefined };
    const pending = (column: object, value: unknown, record: ResourceRecord = {}) =>
        show(ColumnCell, { column: { ...select, ...column } as Column, value, record, edit }).container.textContent;

    it('shows the label of its choice, whose width the control takes', async () => {
        const options = [{ value: '3', label: 'Company news' }];
        expect(pending({ options }, 3)).toBe('Company news');
        expect(pending({ options, placeholder: 'Uncategorized' }, null)).toBe('Uncategorized');
        await vi.dynamicImportSettled();
    });
});
