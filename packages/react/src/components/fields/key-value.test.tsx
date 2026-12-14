// @vitest-environment jsdom
import { cleanup, fireEvent, screen } from '@testing-library/react';
import { afterEach, describe, expect, it } from 'vitest';
import { KeyValueField } from '@/components/fields/key-value';
import { base, classes, controlled, field } from '@/test/fields';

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

    it("keeps a row's inputs and their focus as a row before it goes (U14)", () => {
        controlled({ venue: 'Hall A', floor: '2' }, (props) => <KeyValueField component={base} {...props} />);
        const floor = screen.getByLabelText<HTMLInputElement>('Value 2');
        floor.focus();
        fireEvent.click(screen.getByRole('button', { name: 'Delete row 1' }));
        expect(screen.getByLabelText('Value 1')).toBe(floor);
        expect(floor.value).toBe('2');
        expect(document.activeElement).toBe(floor);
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
        expect(classes(screen.getByLabelText('Key 1'))).toContain('h-control');
        expect(classes(screen.getByLabelText('Value 1'))).toContain('h-control');
        expect(classes(screen.getByRole('button', { name: 'Delete row 1' }))).toContain('size-control');
    });
});
