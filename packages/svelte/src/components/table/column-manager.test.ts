// @vitest-environment jsdom
import { defaultLayout, type Column, type TableLayout } from '@halogenhq/core';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { box, cleanup, render } from '@/test/draw.svelte';
import { textOf } from '@/test/events';
import { component, part } from '@/test/parts';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ColumnManager } from '@/components/table/column-manager';

afterEach(cleanup);

const column = (name: string, label: string): Column =>
    ({ component: 'TextColumn', name, label, sortable: false, searchable: false, toggleable: true }) as Column;

const columns = [column('id', 'ID'), column('title', 'Title'), column('slug', 'Slug')];
const many = Array.from({ length: 10 }, (_, index) => column(`column_${index}`, `Column ${index}`));

// Holds the layout in state, as the table does. The table keeps `title` after the pinned columns.
async function manager(title?: string, shown = columns) {
    const onChange = vi.fn<(layout: TableLayout) => void>();
    const Managed = component(() => {
        const layout = box(defaultLayout(shown));
        return () =>
            part(ColumnManager, {
                columns: shown,
                layout: layout.current,
                defaultLayout: defaultLayout(shown),
                measure: () => 120,
                title,
                onLayout: (next: TableLayout) => {
                    onChange(next);
                    layout.current = next;
                },
            });
    });
    await render(() => part(Managed));
    const list = within(screen.getByRole('list', { name: 'Columns' }));
    return { list, onChange, order: () => list.getAllByRole('listitem').map((item) => item.dataset.column) };
}

async function options(label: string) {
    await fireEvent.click(screen.getByRole('button', { name: `Options of ${label}` }));
    return within(await screen.findByRole('dialog', { name: label }));
}

describe('ColumnManager', () => {
    it('lists the title that the table keeps first as the table shows it, pinned, and neither pins nor moves it (UX-035)', async () => {
        const { list, order } = await manager('title');
        expect(order()).toEqual(['title', 'id', 'slug']);
        const pin = list.getByRole('button', { name: 'Pin Title' });
        expect(pin.getAttribute('aria-pressed')).toBe('true');
        expect(pin).toHaveProperty('ariaDisabled', 'true');
        expect(list.queryByRole('button', { name: 'Reorder Title' })).toBeNull();
        const title = await options('Title');
        expect(title.getByRole('button', { name: 'Move Title up' })).toHaveProperty('ariaDisabled', 'true');
        expect(title.getByRole('button', { name: 'Move Title down' })).toHaveProperty('ariaDisabled', 'true');
    });

    it('moves a column by one place among the others, past the title that the table keeps first', async () => {
        const { order } = await manager('title');
        const slug = await options('Slug');
        await fireEvent.click(slug.getByRole('button', { name: 'Move Slug up' }));
        expect(order()).toEqual(['title', 'slug', 'id']);
        await fireEvent.click(slug.getByRole('button', { name: 'Move Slug down' }));
        expect(order()).toEqual(['title', 'id', 'slug']);
    });

    it("lists the table's own order where the table keeps no title", async () => {
        const { list, order } = await manager();
        expect(order()).toEqual(['id', 'title', 'slug']);
        expect(list.getByRole('button', { name: 'Pin Title' }).getAttribute('aria-pressed')).toBe('false');
    });

    it('lays the table out at once, and offers to reset what changed', async () => {
        const { list, onChange } = await manager();
        expect(screen.queryByRole('button', { name: 'Reset layout' })).toBeNull();
        await fireEvent.click(list.getByRole('checkbox', { name: 'Slug' }));
        expect(onChange.mock.lastCall?.[0]).toMatchObject({ columnVisibility: { slug: false } });
        const slug = await options('Slug');
        const width = slug.getByRole('spinbutton', { name: 'Width of Slug' });
        await fireEvent.input(width, { target: { value: '240' } });
        await fireEvent.blur(width);
        expect(onChange.mock.lastCall?.[0]).toMatchObject({ columnSizing: { slug: 240 } });
        await fireEvent.click(screen.getByRole('button', { name: 'Reset layout', hidden: true }));
        expect(onChange.mock.lastCall?.[0]).toEqual(defaultLayout(columns));
    });

    it('searches a table of ten columns or more, whose found ones no drag moves', async () => {
        await manager();
        expect(screen.queryByRole('textbox', { name: 'Search columns' })).toBeNull();
        cleanup();
        const { list, order } = await manager(undefined, many);
        const search = screen.getByRole('textbox', { name: 'Search columns' });
        await fireEvent.input(search, { target: { value: 'column 7' } });
        expect(order()).toEqual(['column_7']);
        expect(list.queryByRole('button', { name: 'Reorder Column 7' })).toBeNull();
        await fireEvent.input(search, { target: { value: 'nothing' } });
        expect(textOf(screen.getByRole('status'))).toBe('No column matches');
    });

    it("shows each icon's name in a tooltip (UX-073)", async () => {
        const { list } = await manager();
        for (const name of ['Pin ID', 'Options of ID']) {
            const button = list.getByRole('button', { name });
            const tooltip = document.getElementById(button.getAttribute('aria-labelledby') ?? '');
            expect(tooltip?.getAttribute('role')).toBe('tooltip');
            expect(textOf(tooltip)).toBe(name);
        }
    });
});
