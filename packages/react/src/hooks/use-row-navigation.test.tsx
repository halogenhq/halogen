// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useHasRowNavigation, useRowNavigation } from '@/hooks/use-row-navigation';

afterEach(cleanup);

function Rows({ onToggle, onOpen }: { onToggle: (index: number) => void; onOpen: () => void }) {
    const navigation = useRowNavigation({ count: 3, onToggle });
    return (
        <table>
            <tbody onKeyDown={navigation.onKeyDown}>
                {['One', 'Two', 'Three'].map((name, index) => (
                    <tr key={name} aria-label={name} {...navigation.rowProps(index)}>
                        <td>
                            <a
                                href={`/admin/posts/${index}`}
                                tabIndex={-1}
                                onClick={(event) => {
                                    event.preventDefault();
                                    onOpen();
                                }}
                            >
                                {name}
                            </a>
                            <input aria-label={`Note on ${name}`} />
                            <DropdownMenu>
                                <DropdownMenuTrigger>{`Actions of ${name}`}</DropdownMenuTrigger>
                                <DropdownMenuContent>
                                    <DropdownMenuItem>Edit</DropdownMenuItem>
                                    <DropdownMenuItem>Delete</DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </td>
                    </tr>
                ))}
            </tbody>
        </table>
    );
}

function Sheet() {
    return <p>{useHasRowNavigation() ? 'rows' : 'none'}</p>;
}

const row = (name: string) => screen.getByRole('row', { name });

describe('useRowNavigation', () => {
    it('makes the rows one tab stop, which the arrow keys, Home and End move', () => {
        render(<Rows onToggle={() => {}} onOpen={() => {}} />);
        expect(['One', 'Two', 'Three'].map((name) => row(name).tabIndex)).toEqual([0, -1, -1]);
        row('One').focus();
        fireEvent.keyDown(row('One'), { key: 'ArrowDown', code: 'ArrowDown' });
        expect(document.activeElement).toBe(row('Two'));
        expect(row('Two').tabIndex).toBe(0);
        expect(row('One').tabIndex).toBe(-1);
        fireEvent.keyDown(row('Two'), { key: 'End', code: 'End' });
        expect(document.activeElement).toBe(row('Three'));
        fireEvent.keyDown(row('Three'), { key: 'ArrowDown', code: 'ArrowDown' });
        expect(document.activeElement, 'the last row stays').toBe(row('Three'));
        fireEvent.keyDown(row('Three'), { key: 'Home', code: 'Home' });
        expect(document.activeElement).toBe(row('One'));
        fireEvent.keyDown(row('One'), { key: 'ArrowUp', code: 'ArrowUp' });
        expect(document.activeElement, 'the first row stays').toBe(row('One'));
    });

    it("opens the row's link with Enter, and selects it with Space or x", () => {
        const onToggle = vi.fn();
        const onOpen = vi.fn();
        render(<Rows onToggle={onToggle} onOpen={onOpen} />);
        row('Two').focus();
        fireEvent.keyDown(row('Two'), { key: 'Enter', code: 'Enter' });
        expect(onOpen).toHaveBeenCalledTimes(1);
        fireEvent.keyDown(row('Two'), { key: ' ', code: 'Space' });
        fireEvent.keyDown(row('Two'), { key: 'x', code: 'KeyX' });
        expect(onToggle.mock.calls).toEqual([[1], [1]]);
    });

    it('leaves the keys of a field in a row to the field', () => {
        const onToggle = vi.fn();
        render(<Rows onToggle={onToggle} onOpen={() => {}} />);
        const field = screen.getByRole('textbox', { name: 'Note on One' });
        field.focus();
        fireEvent.keyDown(field, { key: 'x', code: 'KeyX' });
        fireEvent.keyDown(field, { key: 'ArrowDown', code: 'ArrowDown' });
        expect(onToggle).not.toHaveBeenCalled();
        expect(document.activeElement).toBe(field);
    });

    it("leaves the keys of a row's open menu to the menu", () => {
        const onToggle = vi.fn();
        render(<Rows onToggle={onToggle} onOpen={() => {}} />);
        fireEvent.click(screen.getByRole('button', { name: 'Actions of One' }));
        const edit = screen.getByRole('menuitem', { name: 'Edit' });
        edit.focus();
        fireEvent.keyDown(edit, { key: 'ArrowDown', code: 'ArrowDown' });
        fireEvent.keyDown(document.activeElement!, { key: 'x', code: 'KeyX' });
        expect(document.activeElement).toBe(screen.getByRole('menuitem', { name: 'Delete' }));
        expect(onToggle).not.toHaveBeenCalled();
    });

    it('tells the shortcut sheet whether the page shows rows that the keyboard moves along', () => {
        const { rerender } = render(
            <>
                <Sheet />
                <Rows onToggle={() => {}} onOpen={() => {}} />
            </>,
        );
        expect(screen.getByText('rows')).not.toBeNull();
        rerender(<Sheet />);
        expect(screen.getByText('none')).not.toBeNull();
    });
});
