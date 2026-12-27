// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { fireEvent, screen } from '@testing-library/vue';
import { act, cleanup } from '@/test/draw';
import { afterEach, describe, expect, it } from 'vitest';
import { Fragment, h } from 'vue';
import BareTagsInputField from '@/components/fields/tags-input.vue';
import { base, classes, controlled, field, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

const TagsInputField = framed(BareTagsInputField);

afterEach(cleanup);

describe('TagsInputField', () => {
    it("sets a chip in the colour that the field declares, and in the registry's own without one", () => {
        const chip = (component: FieldBase) => {
            controlled(['rust'], (props) => h(TagsInputField, { component, ...props }));
            const classes = document.querySelector('[data-slot="combobox-chip"]')!.className;
            cleanup();
            return classes;
        };
        expect(chip(base)).not.toMatch(/\bcolor-/);
        expect(chip({ ...base, color: 'primary' } as FieldBase).split(' ')).toContain('color-primary');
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
        const { onChange } = controlled(['rust'], (props) =>
            h(Fragment, [
                h(TagsInputField, { component: { ...base, suggestions: ['rust', 'laravel'] }, ...props }),
                h('button', { type: 'button' }, 'Save'),
            ]),
        );
        const input = screen.getByLabelText('Title');
        const save = screen.getByRole('button', { name: 'Save' });
        await act(() => input.focus());
        await fireEvent.update(input, 'axum');
        await leave(input, save);
        expect(onChange).toHaveBeenLastCalledWith(['rust', 'axum']);
        expect(await screen.findByText('axum added')).toBeTruthy();
        expect(input).toHaveProperty('value', '');
        await act(() => input.focus());
        await fireEvent.update(input, 'tokio');
        await fireEvent.keyDown(input, { key: 'Escape', code: 'Escape' });
        await leave(input, save);
        expect(onChange).toHaveBeenCalledTimes(1);
    });
});

describe('TagsInputField as a combobox', () => {
    it('builds the tags input with suggestions', async () => {
        controlled([], (props) =>
            h(TagsInputField, { component: { ...base, label: 'Tags', suggestions: ['rust', 'laravel'] }, ...props }),
        );
        await checkCombobox();
    });

    it('builds the tags input without suggestions', async () => {
        controlled(['rust'], (props) => h(TagsInputField, { component: { ...base, label: 'Tags' }, ...props }));
        await checkCombobox();
    });
});

describe("a field's control takes the density's height", () => {
    it("as a tags input, whose chips' box grows from it", () => {
        field(['rust'], (props) => h(TagsInputField, { component: base, ...props }));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-8']),
        );
    });
});
