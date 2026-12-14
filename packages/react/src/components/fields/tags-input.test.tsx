// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, screen, waitFor } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { SelectField } from '@/components/fields/select';
import { TagsInputField } from '@/components/fields/tags-input';
import { base, classes, controlled, field, options } from '@/test/fields';
import { announced, checkCombobox, vietnamese } from '@/test/combobox';

afterEach(cleanup);

describe('TagsInputField', () => {
    it('sets an uncoloured chip on the secondary tone, above the card that the field shows, and a coloured one on its tint', () => {
        const chip = (component: FieldBase) => {
            controlled(['rust'], (props) => <TagsInputField component={component} {...props} />);
            const classes = document.querySelector('[data-slot="combobox-chip"]')!.className.split(' ');
            cleanup();
            return classes;
        };
        expect(chip(base)).toContain('bg-secondary');
        expect(chip(base)).not.toContain('bg-muted');
        expect(chip({ ...base, color: 'primary' } as FieldBase)).toContain('bg-primary-subtle');
        controlled(['draft'], (props) => (
            <SelectField
                component={{ ...base, options, multiple: true, searchable: true }}
                optionsUrl="/admin"
                {...props}
            />
        ));
        expect(document.querySelector('[data-slot="combobox-chip"]')!.className.split(' ')).toContain('bg-secondary');
    });

    it('leaves Tab to the browser on a read-only field without offering to add tags', () => {
        const { onChange } = controlled(['rust'], (props) => (
            <TagsInputField component={{ ...base, readOnly: true, splitKeys: ['Tab'] }} {...props} />
        ));
        const input = screen.getByLabelText('Title');
        expect(input.hasAttribute('placeholder')).toBe(false);
        expect(fireEvent.keyDown(input, { key: 'Tab' })).toBe(true);
        expect(onChange).not.toHaveBeenCalled();
    });

    it('moves a tag by the keys on the handle in its chip, and by its buttons with reorderableWithButtons', async () => {
        const component = { ...base, reorderable: true };
        const { onChange } = controlled(['rust', 'laravel', 'inertia'], (props) => (
            <TagsInputField component={component} {...props} />
        ));
        expect(screen.queryByRole('button', { name: 'Move laravel back' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder inertia' });
        fireEvent.keyDown(handle, { key: ' ' });
        fireEvent.keyDown(handle, { key: 'Home' });
        fireEvent.keyDown(handle, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['inertia', 'rust', 'laravel']);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped inertia at position 1 of 3.'));
        cleanup();
        const buttons = controlled(['rust', 'laravel'], (props) => (
            <TagsInputField component={{ ...component, reorderableWithButtons: true }} {...props} />
        ));
        const back = screen.getByRole('button', { name: 'Move rust back' });
        expect(back.hasAttribute('disabled')).toBe(true);
        // The chip at the start keeps its look and its other buttons, though it can't move back.
        const chip = back.parentElement!;
        expect(chip.className).toContain('has-disabled:opacity-100');
        expect(chip.className).not.toContain('has-disabled:opacity-50');
        fireEvent.click(screen.getByRole('button', { name: 'Move rust forward' }));
        expect(buttons.onChange).toHaveBeenLastCalledWith(['laravel', 'rust']);
    });

    it('adds a tag on Enter, removes one by its button or Backspace, and skips repeats', () => {
        const { onChange } = controlled(['rust'], (props) => <TagsInputField component={base} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: ' laravel ' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'laravel']);
        expect(input).toHaveProperty('value', '');
        fireEvent.change(input, { target: { value: 'rust' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
        fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        expect(onChange).toHaveBeenLastCalledWith(['laravel']);
        fireEvent.keyDown(input, { key: 'Backspace' });
        expect(onChange).toHaveBeenLastCalledWith([]);
    });

    it("adds the tags typed or pasted before a text column's separator, and the rest on Tab", () => {
        const component = { ...base, separator: ',' };
        const { onChange } = controlled([], (props) => <TagsInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'a, b,c' } });
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b']);
        expect(input).toHaveProperty('value', 'c');
        fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b', 'c']);
        expect(input).toHaveProperty('value', '');
    });

    it.each<[string, (input: HTMLElement, save: HTMLElement) => void]>([
        [
            'Tab',
            (input, save) => {
                fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
                act(() => save.focus());
            },
        ],
        [
            'a click on Save',
            (_, save) => {
                fireEvent.pointerDown(save);
                fireEvent.mouseDown(save);
                act(() => save.focus());
                fireEvent.click(save);
            },
        ],
    ])('keeps the text typed as a tag on %s, and drops it on Escape', (_, leave) => {
        const { onChange } = controlled(['rust'], (props) => (
            <>
                <TagsInputField component={{ ...base, suggestions: ['rust', 'laravel'] }} {...props} />
                <button type="button">Save</button>
            </>
        ));
        const input = screen.getByLabelText('Title');
        const save = screen.getByRole('button', { name: 'Save' });
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'axum' } });
        leave(input, save);
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        expect(input).toHaveProperty('value', '');
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'tokio' } });
        fireEvent.keyDown(input, { key: 'Escape', code: 'Escape' });
        leave(input, save);
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('adds a tag on each of its split keys, shows it between its prefix and suffix, and stops at its most', () => {
        const component = { ...base, splitKeys: [' ' as const], tagPrefix: '#', maxItems: 2, color: 'info' as const };
        const { onChange } = controlled(['rust'], (props) => <TagsInputField component={component} {...props} />);
        const input = screen.getByLabelText('Title');
        fireEvent.change(input, { target: { value: 'axum' } });
        fireEvent.keyDown(input, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        const chip = screen.getByText('#axum', { exact: false });
        expect(chip.closest('[data-slot="combobox-chip"]')?.className).toContain('bg-info-subtle');
        fireEvent.change(input, { target: { value: 'tokio' } });
        fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
    });
});

describe('TagsInputField as a combobox', () => {
    it('builds the tags input with suggestions', async () => {
        controlled([], (props) => (
            <TagsInputField component={{ ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }} {...props} />
        ));
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => <TagsInputField component={{ ...base, label: 'Tags' }} {...props} />);
        await checkCombobox();
    });
});

describe('TagsInputField announcements', () => {
    afterEach(() => {
        vi.restoreAllMocks();
        vi.mocked(usePage).mockRestore();
    });

    it('names the tag that the tags input removes', async () => {
        vietnamese();
        controlled(['rust'], (props) => <TagsInputField component={{ ...base, label: 'Tags' }} {...props} />);
        fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        await waitFor(() => expect(announced()).toContain('Đã bỏ rust'));
    });
});

describe("a field's control takes the density's height", () => {
    it("as a tags input, whose chips' box grows from it", () => {
        field(['rust'], (props) => <TagsInputField component={base} {...props} />);
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-control', 'py-0.5']),
        );
    });
});
