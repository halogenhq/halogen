// @vitest-environment jsdom
import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { cleanup, render, screen } from '@testing-library/react';
import type { ReactElement } from 'react';
import { afterEach, describe, expect, it } from 'vitest';
import { DateTimePickerField } from '@/components/fields/date-time-picker';
import { KeyValueField } from '@/components/fields/key-value';
import { SelectField } from '@/components/fields/select';
import { TagsInputField } from '@/components/fields/tags-input';
import { TextInputField } from '@/components/fields/text-input';
import { ToggleButtonsField } from '@/components/fields/toggle-buttons';

afterEach(cleanup);

const base: FieldBase = { name: 'title', label: 'Title', required: false };
const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

function field(value: FormDataConvertible, draw: (props: Omit<FieldProps<unknown>, 'component'>) => ReactElement) {
    render(draw({ value, onChange: () => {}, id: 'title', disabled: false }));
}

const classes = (element: Element | null) => element?.className.split(' ') ?? [];

// The registry's controls are 32 px whatever the density; the token beside the registry's height wins in the
// stylesheet, so a field is 28 px in the compact density and 44 px on a coarse pointer, as the list's controls are.
describe("a field's control takes the density's height", () => {
    it('as a text input, with or without an affix', () => {
        field('Hello', (props) => <TextInputField component={base} {...props} />);
        expect(classes(screen.getByLabelText('Title'))).toContain('h-control');
        cleanup();
        field('Hello', (props) => <TextInputField component={{ ...base, prefix: '/' } as FieldBase} {...props} />);
        expect(classes(screen.getByLabelText('Title').closest('[data-slot="input-group"]'))).toContain('h-control');
    });

    it('as a plain, a searchable and a multiple select', () => {
        field('draft', (props) => (
            <SelectField component={{ ...base, options }} optionsUrl="/admin/posts" {...props} />
        ));
        expect(classes(screen.getByRole('combobox'))).toContain('data-[size=default]:h-control');
        cleanup();
        field(null, (props) => (
            <SelectField component={{ ...base, options, searchable: true }} optionsUrl="/admin/posts" {...props} />
        ));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="input-group"]'))).toContain('h-control');
        cleanup();
        field(['draft'], (props) => (
            <SelectField
                component={{ ...base, options, searchable: true, multiple: true }}
                optionsUrl="/admin/posts"
                {...props}
            />
        ));
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-control', 'py-0.5']),
        );
    });

    it("as a tags input, whose chips' box grows from it", () => {
        field(['rust'], (props) => <TagsInputField component={base} {...props} />);
        expect(classes(screen.getByRole('combobox').closest('[data-slot="combobox-chips"]'))).toEqual(
            expect.arrayContaining(['min-h-control', 'py-0.5']),
        );
    });

    it("as a key and a value, with the row's delete button as square", () => {
        field({ venue: 'Hall A' }, (props) => <KeyValueField component={base} {...props} />);
        expect(classes(screen.getByLabelText('Key 1'))).toContain('h-control');
        expect(classes(screen.getByLabelText('Value 1'))).toContain('h-control');
        expect(classes(screen.getByRole('button', { name: 'Delete row 1' }))).toContain('size-control');
    });

    it("as toggle buttons, at the height of the field's size", () => {
        field('draft', (props) => <ToggleButtonsField component={{ ...base, options }} {...props} />);
        expect(classes(screen.getByRole('button', { name: 'Draft' }))).toEqual(
            expect.arrayContaining(['h-control', 'min-w-control']),
        );
        cleanup();
        field('draft', (props) => <ToggleButtonsField component={{ ...base, options, size: 'sm' }} {...props} />);
        expect(classes(screen.getByRole('button', { name: 'Draft' }))).toEqual(
            expect.arrayContaining(['h-control-sm', 'min-w-control-sm']),
        );
    });

    it("as a date's input and a time's segments, whose day period grows to its text", () => {
        field(null, (props) => <DateTimePickerField component={{ ...base, inputWidth: '10rem' }} {...props} />);
        expect(classes(screen.getByLabelText('Title'))).toContain('h-control');
        const time = screen.getByRole('group', { name: 'Time of Title' });
        expect(classes(time)).toContain('h-control');
        expect(time.className).not.toMatch(/(^|\s)\S*:w-\S+/);
    });
});
