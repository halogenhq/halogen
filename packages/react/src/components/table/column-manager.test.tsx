// @vitest-environment jsdom
import { defaultLayout, type Column, type TableLayout } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { useState } from 'react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ColumnManager } from '@/components/table/column-manager';

afterEach(cleanup);

const column = (name: string, label: string): Column =>
    ({ component: 'TextColumn', name, label, sortable: false, searchable: false, toggleable: true }) as Column;

const columns = [column('id', 'ID'), column('title', 'Title'), column('slug', 'Slug')];
const many = Array.from({ length: 10 }, (_, index) => column(`column_${index}`, `Column ${index}`));

// Holds the layout in state, as the table does. The table keeps `title` after the pinned columns.
function manager(title?: string, shown = columns) {
    const onChange = vi.fn<(layout: TableLayout) => void>();
    function Managed() {
        const [layout, setLayout] = useState(() => defaultLayout(shown));
        return (
            <ColumnManager
                columns={shown}
                layout={layout}
                defaultLayout={defaultLayout(shown)}
                measure={() => 120}
                title={title}
                onChange={(next) => {
                    onChange(next);
                    setLayout(next);
                }}
            />
        );
    }
    render(<Managed />);
    const list = within(screen.getByRole('list', { name: 'Columns' }));
    return { list, onChange, order: () => list.getAllByRole('listitem').map((item) => item.dataset.column) };
}

async function options(label: string) {
    fireEvent.click(screen.getByRole('button', { name: `Options of ${label}` }));
    return within(await screen.findByRole('dialog', { name: label }));
}

describe('ColumnManager', () => {
    it('lists the title that the table keeps first as the table shows it, pinned, and neither pins nor moves it (UX-035)', async () => {
        const { list, order } = manager('title');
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
        const { order } = manager('title');
        const slug = await options('Slug');
        fireEvent.click(slug.getByRole('button', { name: 'Move Slug up' }));
        expect(order()).toEqual(['title', 'slug', 'id']);
        fireEvent.click(slug.getByRole('button', { name: 'Move Slug down' }));
        expect(order()).toEqual(['title', 'id', 'slug']);
    });

    it("lists the table's own order where the table keeps no title", () => {
        const { list, order } = manager();
        expect(order()).toEqual(['id', 'title', 'slug']);
        expect(list.getByRole('button', { name: 'Pin Title' }).getAttribute('aria-pressed')).toBe('false');
    });

    it('lays the table out at once, and offers to reset what changed', async () => {
        const { list, onChange } = manager();
        expect(screen.queryByRole('button', { name: 'Reset layout' })).toBeNull();
        fireEvent.click(list.getByRole('checkbox', { name: 'Slug' }));
        expect(onChange.mock.lastCall?.[0]).toMatchObject({ columnVisibility: { slug: false } });
        const slug = await options('Slug');
        const width = slug.getByRole('spinbutton', { name: 'Width of Slug' });
        fireEvent.input(width, { target: { value: '240' } });
        fireEvent.blur(width);
        expect(onChange.mock.lastCall?.[0]).toMatchObject({ columnSizing: { slug: 240 } });
        fireEvent.click(screen.getByRole('button', { name: 'Reset layout', hidden: true }));
        expect(onChange.mock.lastCall?.[0]).toEqual(defaultLayout(columns));
    });

    it('searches a table of ten columns or more, whose found ones no drag moves', () => {
        manager();
        expect(screen.queryByRole('textbox', { name: 'Search columns' })).toBeNull();
        cleanup();
        const { list, order } = manager(undefined, many);
        const search = screen.getByRole('textbox', { name: 'Search columns' });
        fireEvent.input(search, { target: { value: 'column 7' } });
        expect(order()).toEqual(['column_7']);
        expect(list.queryByRole('button', { name: 'Reorder Column 7' })).toBeNull();
        fireEvent.input(search, { target: { value: 'nothing' } });
        expect(screen.getByRole('status').textContent).toBe('No column matches.');
    });

    it("shows each icon's name in a tooltip (UX-073)", () => {
        const { list } = manager();
        for (const name of ['Pin ID', 'Options of ID']) {
            const button = list.getByRole('button', { name });
            const tooltip = document.getElementById(button.getAttribute('aria-labelledby') ?? '');
            expect(tooltip?.getAttribute('role')).toBe('tooltip');
            expect(tooltip?.textContent).toBe(name);
        }
    });
});
