// @vitest-environment jsdom
import { defaultLayout, type Column, type TableLayout } from '@halogenhq/core';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ColumnManager } from '@/components/table/column-manager';

afterEach(cleanup);

const column = (name: string, label: string): Column =>
    ({ component: 'TextColumn', name, label, sortable: false, searchable: false, toggleable: true }) as Column;

const columns = [column('id', 'ID'), column('title', 'Title'), column('slug', 'Slug')];

// The table keeps `title` after the pinned columns.
async function manager(title?: string) {
    const layout = defaultLayout(columns);
    render(
        <ColumnManager
            columns={columns}
            layout={layout}
            defaultLayout={layout}
            measure={() => 120}
            title={title}
            onApply={vi.fn()}
        />,
    );
    fireEvent.click(screen.getByRole('button', { name: 'Columns' }));
    return within(await screen.findByRole('list', { name: 'Columns' }));
}

describe('ColumnManager', () => {
    it('lists the title that the table keeps first as the table shows it, pinned, and neither pins nor moves it (UX-035)', async () => {
        const list = await manager('title');
        expect(list.getAllByRole('listitem').map((item) => item.dataset.column)).toEqual(['title', 'id', 'slug']);
        const pin = list.getByRole('button', { name: 'Pin Title' });
        expect(pin.getAttribute('aria-pressed')).toBe('true');
        expect(pin).toHaveProperty('ariaDisabled', 'true');
        expect(list.getByRole('button', { name: 'Move Title up' })).toHaveProperty('ariaDisabled', 'true');
        expect(list.getByRole('button', { name: 'Move Title down' })).toHaveProperty('ariaDisabled', 'true');
        expect(list.getByRole('button', { name: 'Move ID up' })).toHaveProperty('ariaDisabled', 'true');
    });

    it('moves a column by one place among the others, past the title that the table keeps first', async () => {
        const list = await manager('title');
        fireEvent.click(list.getByRole('button', { name: 'Move Slug up' }));
        expect(list.getAllByRole('listitem').map((item) => item.dataset.column)).toEqual(['title', 'slug', 'id']);
        fireEvent.click(list.getByRole('button', { name: 'Move Slug down' }));
        expect(list.getAllByRole('listitem').map((item) => item.dataset.column)).toEqual(['title', 'id', 'slug']);
    });

    it("lists the table's own order where the table keeps no title", async () => {
        const list = await manager();
        expect(list.getAllByRole('listitem').map((item) => item.dataset.column)).toEqual(['id', 'title', 'slug']);
        expect(list.getByRole('button', { name: 'Pin Title' }).getAttribute('aria-pressed')).toBe('false');
    });

    // T42.11: the table's new layout renders once the manager has closed, never during its exit.
    it('hands the table the draft once Apply has closed the manager', async () => {
        const layout = defaultLayout(columns);
        let expanded: string | null = null;
        const onApply = vi.fn<(layout: TableLayout) => void>(() => {
            expanded = screen.getByRole('button', { name: 'Columns' }).getAttribute('aria-expanded');
        });
        render(
            <ColumnManager
                columns={columns}
                layout={layout}
                defaultLayout={layout}
                measure={() => 120}
                onApply={onApply}
            />,
        );
        fireEvent.click(screen.getByRole('button', { name: 'Columns' }));
        const list = within(await screen.findByRole('list', { name: 'Columns' }));
        fireEvent.click(list.getByRole('checkbox', { name: 'Slug' }));
        fireEvent.click(screen.getByRole('button', { name: 'Apply' }));
        await waitFor(() => expect(onApply).toHaveBeenCalledOnce());
        expect(expanded, 'the manager had closed').toBe('false');
        expect(onApply.mock.lastCall?.[0]).toMatchObject({ columnVisibility: { slug: false } });
        await waitFor(() => expect(screen.queryByRole('list', { name: 'Columns' })).toBeNull());
    });

    // T42.11: a click doesn't focus a button in every browser, so focus goes back to the trigger rather than to what
    // held it before the click.
    it('takes the modal off the page once Apply closes it, and gives the focus back to the Columns button', async () => {
        const layout = defaultLayout(columns);
        const onApply = vi.fn<(layout: TableLayout) => void>();
        render(
            <ColumnManager
                columns={columns}
                layout={layout}
                defaultLayout={layout}
                managerLayout="modal"
                measure={() => 120}
                onApply={onApply}
            />,
        );
        const button = screen.getByRole('button', { name: 'Columns' });
        fireEvent.click(button);
        const dialog = within(await screen.findByRole('dialog', { name: 'Columns' }));
        expect(button.getAttribute('aria-controls'), "the button is the dialog's trigger").toBe(
            screen.getByRole('dialog').id,
        );
        fireEvent.click(dialog.getByRole('checkbox', { name: 'Slug' }));
        fireEvent.click(dialog.getByRole('button', { name: 'Apply' }));
        await waitFor(() => expect(onApply).toHaveBeenCalledOnce());
        await waitFor(() => expect(screen.queryByRole('dialog', { hidden: true })).toBeNull());
        expect(button.hasAttribute('data-open')).toBe(false);
        expect(document.activeElement).toBe(button);
    });

    it("shows each icon's name in a tooltip (UX-073)", async () => {
        const list = await manager();
        const pin = list.getByRole('button', { name: 'Pin ID' });
        const tooltip = document.getElementById(pin.getAttribute('aria-labelledby') ?? '');
        expect(tooltip?.getAttribute('role')).toBe('tooltip');
        expect(tooltip?.textContent).toBe('Pin ID');
    });
});
