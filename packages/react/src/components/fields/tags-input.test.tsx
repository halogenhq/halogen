// @vitest-environment jsdom
import type { FieldBase } from '@halogenhq/core';
import { act, cleanup, fireEvent, screen } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { TagsInputField as BareTagsInputField } from '@/components/fields/tags-input';
import { base, classes, controlled, field, framed } from '@/test/fields';
import { checkCombobox } from '@/test/combobox';

const TagsInputField = framed((props: Omit<ComponentProps<typeof BareTagsInputField>, 'optionsUrl' | 'path'>) => (
    <BareTagsInputField {...props} optionsUrl="/admin/posts" path="title" />
));

afterEach(cleanup);

describe('TagsInputField', () => {
    it("sets a chip in the colour that the field declares, and in the registry's own without one", () => {
        const chip = (component: FieldBase) => {
            controlled(['rust'], (props) => <TagsInputField component={component} {...props} />);
            const classes = document.querySelector('[data-slot="combobox-chip"]')!.className;
            cleanup();
            return classes;
        };
        expect(chip(base)).not.toMatch(/\bcolor-/);
        expect(chip({ ...base, color: 'primary' } as FieldBase).split(' ')).toContain('color-primary');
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
    ])('keeps the text typed as a tag on %s, and drops it on Escape', async (_, leave) => {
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
        expect(await screen.findByText('axum added')).toBeTruthy();
        expect(input).toHaveProperty('value', '');
        act(() => input.focus());
        fireEvent.change(input, { target: { value: 'tokio' } });
        fireEvent.keyDown(input, { key: 'Escape', code: 'Escape' });
        leave(input, save);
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

describe("a field's control takes the density's height", () => {
    it("as a tags input, whose chips' box grows from it", () => {
        field(['rust'], (props) => <TagsInputField component={base} {...props} />);
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-8']),
        );
    });
});
