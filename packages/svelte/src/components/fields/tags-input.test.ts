// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { screen, waitFor } from '@testing-library/svelte';
import { fireEvent } from '@/test/events';
import { act, cleanup } from '@/test/draw.svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { part } from '@/test/parts';
import BareTagsInputField from '@/components/fields/tags-input.svelte';
import { base, classes, controlled, field, framed } from '@/test/fields';
import { announced, checkCombobox, vietnamese } from '@/test/combobox';

const TagsInputField = framed(BareTagsInputField);

afterEach(cleanup);

describe('TagsInputField', () => {
    it("sets a chip in the colour that the field declares, and in the registry's own without one", () => {
        const chip = (component: FieldBase) => {
            controlled(['rust'], (props) => part(TagsInputField, { component, ...props }));
            const classes = document.querySelector('[data-slot="combobox-chip"]')!.className;
            cleanup();
            return classes;
        };
        expect(chip(base)).not.toMatch(/\bcolor-/);
        expect(chip({ ...base, color: 'primary' } as FieldBase).split(' ')).toContain('color-primary');
    });

    it('leaves Tab to the browser on a read-only field without offering to add tags', async () => {
        const { onChange } = controlled(['rust'], (props) =>
            part(TagsInputField, { component: { ...base, readOnly: true, splitKeys: ['Tab'] }, ...props }),
        );
        const input = screen.getByLabelText('Title');
        expect(input.hasAttribute('placeholder')).toBe(false);
        const tab = new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true });
        await fireEvent(input, tab);
        expect(tab.defaultPrevented).toBe(false);
        expect(onChange).not.toHaveBeenCalled();
    });

    it('moves a tag by the keys on the handle in its chip, and by its buttons with reorderableWithButtons', async () => {
        const component = { ...base, reorderable: true };
        const { onChange } = controlled(['rust', 'laravel', 'inertia'], (props) =>
            part(TagsInputField, { component, ...props }),
        );
        expect(screen.queryByRole('button', { name: 'Move laravel back' })).toBeNull();
        const handle = screen.getByRole('button', { name: 'Reorder inertia' });
        await fireEvent.keyDown(handle, { key: ' ' });
        await fireEvent.keyDown(handle, { key: 'Home' });
        await fireEvent.keyDown(handle, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['inertia', 'rust', 'laravel']);
        await waitFor(() => expect(screen.getByRole('alert').textContent).toBe('Dropped inertia at position 1 of 3'));
        cleanup();
        const buttons = controlled(['rust', 'laravel'], (props) =>
            part(TagsInputField, { component: { ...component, reorderableWithButtons: true }, ...props }),
        );
        const back = screen.getByRole('button', { name: 'Move rust back' });
        expect(back.getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(back);
        expect(buttons.onChange).not.toHaveBeenCalled();
        await fireEvent.click(screen.getByRole('button', { name: 'Move rust forward' }));
        expect(buttons.onChange).toHaveBeenLastCalledWith(['laravel', 'rust']);
    });

    it('adds a tag on Enter, removes one by its button or Backspace, and skips repeats', async () => {
        const { onChange } = controlled(['rust'], (props) => part(TagsInputField, { component: base, ...props }));
        const input = screen.getByLabelText('Title');
        await fireEvent.input(input, ' laravel ');
        await fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'laravel']);
        expect(input).toHaveProperty('value', '');
        await fireEvent.input(input, 'rust');
        await fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
        await fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        expect(onChange).toHaveBeenLastCalledWith(['laravel']);
        await fireEvent.keyDown(input, { key: 'Backspace' });
        expect(onChange).toHaveBeenLastCalledWith([]);
    });

    it("adds the tags typed or pasted before a text column's separator, and the rest on Tab", async () => {
        const component = { ...base, separator: ',' };
        const { onChange } = controlled([], (props) => part(TagsInputField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        await act(() => input.focus());
        await fireEvent.input(input, 'a, b,c');
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b']);
        expect(input).toHaveProperty('value', 'c');
        await fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
        expect(onChange).toHaveBeenLastCalledWith(['a', 'b', 'c']);
        expect(input).toHaveProperty('value', '');
    });

    it.each<[string, (input: HTMLElement, save: HTMLElement) => Promise<void>]>([
        [
            'Tab',
            async (input, save) => {
                await fireEvent.keyDown(input, { key: 'Tab', code: 'Tab' });
                await act(() => save.focus());
            },
        ],
        [
            'a click on Save',
            async (_, save) => {
                await fireEvent.pointerDown(save);
                await fireEvent.mouseDown(save);
                await act(() => save.focus());
                await fireEvent.click(save);
            },
        ],
    ])('keeps the text typed as a tag on %s, and drops it on Escape', async (_, leave) => {
        const { onChange } = controlled(['rust'], (props) => [
            part(TagsInputField, { component: { ...base, suggestions: ['rust', 'laravel'] }, ...props }),
            part('button', { type: 'button' }, 'Save'),
        ]);
        const input = screen.getByLabelText('Title');
        const save = screen.getByRole('button', { name: 'Save' });
        await act(() => input.focus());
        await fireEvent.input(input, 'axum');
        await leave(input, save);
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        expect(input).toHaveProperty('value', '');
        await act(() => input.focus());
        await fireEvent.input(input, 'tokio');
        await fireEvent.keyDown(input, { key: 'Escape', code: 'Escape' });
        await leave(input, save);
        expect(onChange).toHaveBeenCalledTimes(1);
    });

    it('adds a tag on each of its split keys, shows it between its prefix and suffix, and stops at its most', async () => {
        const component = { ...base, splitKeys: [' ' as const], tagPrefix: '#', maxItems: 2, color: 'info' as const };
        const { onChange } = controlled(['rust'], (props) => part(TagsInputField, { component, ...props }));
        const input = screen.getByLabelText('Title');
        await fireEvent.input(input, 'axum');
        await fireEvent.keyDown(input, { key: ' ' });
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        const chip = screen.getByText('#axum', { exact: false });
        expect(chip.closest('[data-slot="combobox-chip"]')?.className).toContain('color-info');
        await fireEvent.input(input, 'tokio');
        await fireEvent.keyDown(input, { key: 'Enter' });
        expect(onChange).toHaveBeenCalledTimes(1);
    });
});

describe('TagsInputField as a combobox', () => {
    it('builds the tags input with suggestions', async () => {
        controlled([], (props) =>
            part(TagsInputField, { component: { ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }, ...props }),
        );
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => part(TagsInputField, { component: { ...base, label: 'Tags' }, ...props }));
        await checkCombobox();
    });
});

describe('TagsInputField announcements', () => {
    afterEach(() => {
        vi.restoreAllMocks();
    });

    it('names the tag that the tags input removes', async () => {
        vietnamese();
        controlled(['rust'], (props) => part(TagsInputField, { component: { ...base, label: 'Tags' }, ...props }));
        await fireEvent.click(screen.getByRole('button', { name: 'Remove rust' }));
        await waitFor(() => expect(announced()).toContain('Đã bỏ rust'));
    });
});

describe("a field's control takes the density's height", () => {
    it("as a tags input, whose chips' box grows from it", () => {
        field(['rust'], (props) => part(TagsInputField, { component: base, ...props }));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-8']),
        );
    });
});
