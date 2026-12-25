// @vitest-environment jsdom
import { act, cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { KeyValueField as BareKeyValueField } from '@/components/fields/key-value';
import { toast } from '@/lib/toast';
import { base, classes, controlled, field, framed } from '@/test/fields';

const KeyValueField = framed(BareKeyValueField, { group: true });

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(),
}));

afterEach(cleanup);

describe('KeyValueField', () => {
    it('edits a row per key, adds and deletes rows, and leaves out a row without a key', () => {
        const { onChange, set } = controlled({ venue: 'Hall A' }, (props) => (
            <KeyValueField component={base} {...props} />
        ));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('value', 'venue');
        fireEvent.change(screen.getByLabelText('Value 1'), { target: { value: 'Hall B' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
        fireEvent.click(screen.getByRole('button', { name: 'Add row' }));
        expect(onChange).toHaveBeenCalledTimes(1);
        fireEvent.change(screen.getByLabelText('Value 2'), { target: { value: '2' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
        expect(screen.getByLabelText('Value 2')).toHaveProperty('value', '2');
        fireEvent.change(screen.getByLabelText('Key 2'), { target: { value: 'floor' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B', floor: '2' });
        fireEvent.click(screen.getByRole('button', { name: 'Delete row 1' }));
        expect(onChange).toHaveBeenLastCalledWith({ floor: '2' });
        set({});
        expect(screen.queryByLabelText('Key 1')).toBeNull();
    });

    it("keeps a row's inputs as a row before it goes (U14), focuses the row, and puts the other back", async () => {
        const { onChange } = controlled({ venue: 'Hall A', floor: '2' }, (props) => (
            <KeyValueField component={base} {...props} />
        ));
        const floor = screen.getByLabelText<HTMLInputElement>('Value 2');
        fireEvent.click(screen.getByRole('button', { name: 'Delete row 1' }));
        expect(screen.getByLabelText('Value 1')).toBe(floor);
        expect(floor.value).toBe('2');
        await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Key 1')));
        const { title, button } = vi.mocked(toast).mock.lastCall![0];
        expect(title).toBe('Deleted venue');
        act(() => button!.onClick());
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall A', floor: '2' });
        await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Key 1')));
        fireEvent.click(screen.getByRole('button', { name: 'Add row' }));
        await waitFor(() => expect(document.activeElement).toBe(screen.getByLabelText('Key 3')));
    });

    it("keeps the pairs of a list in their order, which a row's handle moves from the keyboard (T32.5)", async () => {
        const component = { ...base, reorderable: true };
        const pairs = [
            ['door', '2468#'],
            ['wifi', 'forge-guest'],
            ['call', 'Linh'],
        ];
        const { onChange } = controlled(pairs, (props) => <KeyValueField component={component} {...props} />);
        expect(screen.getAllByRole('textbox').map((input) => (input as HTMLInputElement).value)).toEqual([
            'door',
            '2468#',
            'wifi',
            'forge-guest',
            'call',
            'Linh',
        ]);
        expect(screen.queryByRole('button', { name: 'Move door down' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder call' });
        fireEvent.keyDown(handle, { key: ' ' });
        fireEvent.keyDown(handle, { key: 'Home' });
        fireEvent.keyDown(handle, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith([
            ['call', 'Linh'],
            ['door', '2468#'],
            ['wifi', 'forge-guest'],
        ]);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped call at position 1 of 3'));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('value', 'call');
        fireEvent.change(screen.getByLabelText('Value 3'), { target: { value: 'forge-staff' } });
        expect(onChange).toHaveBeenLastCalledWith([
            ['call', 'Linh'],
            ['door', '2468#'],
            ['wifi', 'forge-staff'],
        ]);
    });

    it('names a row without a key by its place, and moves a row with buttons', () => {
        const component = { ...base, reorderable: true, reorderableWithButtons: true };
        const { onChange } = controlled([['door', '2468#']], (props) => (
            <KeyValueField component={component} {...props} />
        ));
        fireEvent.click(screen.getByRole('button', { name: 'Add row' }));
        expect(screen.getByRole('button', { name: 'Reorder Row 2' })).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Move door up' }).getAttribute('aria-disabled')).toBe('true');
        fireEvent.change(screen.getByLabelText('Key 2'), { target: { value: 'wifi' } });
        fireEvent.click(screen.getByRole('button', { name: 'Move wifi up' }));
        expect(onChange).toHaveBeenLastCalledWith([
            ['wifi', ''],
            ['door', '2468#'],
        ]);
    });

    it('offers no handle on a map, whose keys keep no order, nor on a locked list', () => {
        controlled({ door: '2468#' }, (props) => <KeyValueField component={base} {...props} />);
        expect(screen.queryByRole('button', { name: 'Reorder door' })).toBeNull();
        cleanup();
        controlled([['door', '2468#']], (props) => (
            <KeyValueField component={{ ...base, reorderable: true, readOnly: true }} {...props} />
        ));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('value', 'door');
        expect(screen.queryByRole('button', { name: 'Reorder door' })).toBeNull();
    });

    it('keeps its stored keys and offers no add or delete button when it is locked', () => {
        const component = { ...base, withoutAdding: true, withoutDeleting: true, withoutEditingKeys: true };
        const { onChange } = controlled({ venue: 'Hall A' }, (props) => (
            <KeyValueField component={component} {...props} />
        ));
        expect(screen.getByLabelText('Key 1')).toHaveProperty('readOnly', true);
        expect(screen.queryByRole('button', { name: 'Add row' })).toBeNull();
        expect(screen.queryByRole('button', { name: 'Delete row 1' })).toBeNull();
        fireEvent.change(screen.getByLabelText('Value 1'), { target: { value: 'Hall B' } });
        expect(onChange).toHaveBeenLastCalledWith({ venue: 'Hall B' });
    });
});

describe("a field's control takes the density's height", () => {
    it("as a key and a value, with the row's delete button as square", () => {
        field({ venue: 'Hall A' }, (props) => <KeyValueField component={base} {...props} />);
        expect(classes(screen.getByLabelText('Key 1'))).toContain('h-8');
        expect(classes(screen.getByLabelText('Value 1'))).toContain('h-8');
        expect(classes(screen.getByRole('button', { name: 'Delete row 1' }))).toContain('size-8');
    });
});
