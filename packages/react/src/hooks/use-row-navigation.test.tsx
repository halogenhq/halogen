// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { RecordRow, RecordRows } from '@/components/table/data-table-row';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useHasNavigation } from '@/hooks/use-row-navigation';

afterEach(cleanup);

type RowsProps = { names?: string[]; onRowToggle?: (key: string) => void; onOpen?: () => void };

function Rows({ names = ['One', 'Two', 'Three'], onRowToggle = () => {}, onOpen = () => {} }: RowsProps) {
    return (
        <table>
            <RecordRows onRowToggle={onRowToggle}>
                {names.map((name, index) => (
                    <RecordRow key={name} value={name.toLowerCase()} index={index} aria-label={name}>
                        <td>
                            <a
                                href={`/admin/posts/${name}`}
                                tabIndex={-1}
                                onClick={(event) => {
                                    event.preventDefault();
                                    onOpen();
                                }}
                            >
                                {name}
                            </a>
                        </td>
                        <td>
                            <input aria-label={`Note on ${name}`} />
                            <DropdownMenu>
                                <DropdownMenuTrigger>{`Actions of ${name}`}</DropdownMenuTrigger>
                                <DropdownMenuContent>
                                    <DropdownMenuItem>Edit</DropdownMenuItem>
                                    <DropdownMenuItem>Delete</DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </td>
                    </RecordRow>
                ))}
            </RecordRows>
        </table>
    );
}

function Sheet() {
    return <p>{useHasNavigation('rows') ? 'rows' : 'none'}</p>;
}

const row = (name: string) => screen.getByRole('row', { name });
const settle = () => act(() => new Promise((resolve) => setTimeout(resolve, 0)));

describe('RecordRows', () => {
    it('makes the rows one tab stop, which the arrow keys, Home and End move', async () => {
        const user = userEvent.setup();
        render(<Rows />);
        await settle();
        expect(['One', 'Two', 'Three'].map((name) => row(name).tabIndex)).toEqual([0, -1, -1]);
        await user.tab();
        expect(document.activeElement).toBe(row('One'));
        await user.keyboard('{ArrowDown}');
        expect(document.activeElement).toBe(row('Two'));
        expect(row('Two').tabIndex).toBe(0);
        expect(row('One').tabIndex).toBe(-1);
        await user.keyboard('{End}');
        expect(document.activeElement).toBe(row('Three'));
        await user.keyboard('{ArrowDown}');
        expect(document.activeElement, 'the last row stays').toBe(row('Three'));
        await user.keyboard('{Home}');
        expect(document.activeElement).toBe(row('One'));
        await user.keyboard('{ArrowUp}');
        expect(document.activeElement, 'the first row stays').toBe(row('One'));
    });

    it("opens the row's link with Enter, and selects its record with Space or x", async () => {
        const user = userEvent.setup();
        const onRowToggle = vi.fn();
        const onOpen = vi.fn();
        render(<Rows onRowToggle={onRowToggle} onOpen={onOpen} />);
        await settle();
        act(() => row('Two').focus());
        await user.keyboard('{Enter}');
        expect(onOpen).toHaveBeenCalledTimes(1);
        await user.keyboard(' x');
        expect(onRowToggle.mock.calls).toEqual([['two'], ['two']]);
    });

    it('takes the tab stop to the row of a control that takes the focus', async () => {
        render(<Rows />);
        await settle();
        act(() => screen.getByRole('button', { name: 'Actions of Three' }).focus());
        expect(row('Three').tabIndex).toBe(0);
        expect(row('One').tabIndex).toBe(-1);
    });

    it('hands the focus of a row that leaves to the row that takes its place, or the last', async () => {
        const { rerender } = render(<Rows />);
        await settle();
        act(() => row('Two').focus());
        rerender(<Rows names={['One', 'Three']} />);
        await settle();
        expect(document.activeElement).toBe(row('Three'));
        rerender(<Rows names={['One']} />);
        await settle();
        expect(document.activeElement).toBe(row('One'));
    });

    it('keeps the focus on its record when the rows reorder', async () => {
        const { rerender } = render(<Rows />);
        await settle();
        act(() => row('Two').focus());
        rerender(<Rows names={['Three', 'Two', 'One']} />);
        await settle();
        expect(document.activeElement).toBe(row('Two'));
        expect(row('Two').tabIndex).toBe(0);
    });

    it('leaves the keys of a field in a row to the field', async () => {
        const user = userEvent.setup();
        const onRowToggle = vi.fn();
        render(<Rows onRowToggle={onRowToggle} />);
        await settle();
        const field = screen.getByRole('textbox', { name: 'Note on One' });
        await user.click(field);
        await user.keyboard('x{ArrowDown}');
        expect(onRowToggle).not.toHaveBeenCalled();
        expect(document.activeElement).toBe(field);
    });

    it("leaves the keys of a row's open menu to the menu", async () => {
        const onRowToggle = vi.fn();
        render(<Rows onRowToggle={onRowToggle} />);
        await settle();
        fireEvent.click(screen.getByRole('button', { name: 'Actions of One' }));
        const edit = screen.getByRole('menuitem', { name: 'Edit' });
        edit.focus();
        fireEvent.keyDown(edit, { key: 'ArrowDown', code: 'ArrowDown' });
        fireEvent.keyDown(document.activeElement!, { key: 'x', code: 'KeyX' });
        expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Delete' }));
        expect(onRowToggle).not.toHaveBeenCalled();
    });

    it("draws the focused row's ring through core's record-row pattern, on its cells above pinned ones", () => {
        render(<Rows />);
        expect([...row('One').classList]).toContain('record-row');
    });

    it('tells the shortcut sheet whether the page shows rows that the keyboard moves along', () => {
        const { rerender } = render(
            <>
                <Sheet />
                <Rows />
            </>,
        );
        expect(screen.getByText('rows')).not.toBeNull();
        rerender(<Sheet />);
        expect(screen.getByText('none')).not.toBeNull();
    });
});
