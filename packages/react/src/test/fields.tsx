import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { act, render } from '@testing-library/react';
import { useState, type ComponentType, type ReactElement } from 'react';
import { vi } from 'vitest';
import { FieldFrame } from '@/components/fields/field-frame';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const picker = { ...base, inputWidth: '10rem' };
export const native = { ...picker, native: true };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

export type Contract = Omit<FieldProps<unknown>, 'component'>;

// A control as a form draws it, within its field's frame.
export function framed<Props extends FieldProps<FieldBase>>(
    Control: ComponentType<Props>,
    frame: { group?: boolean; labelInside?: boolean } = {},
) {
    return function Framed(props: Props) {
        const { component, id, value, error, disabled } = props;
        return (
            <FieldFrame {...frame} component={component} id={id} value={value} error={error} disabled={disabled}>
                <Control {...props} />
            </FieldFrame>
        );
    };
}

// Holds the value in state, as the form store does. `onChange` records what the field writes, and `set` writes a value
// from elsewhere, as a reset does.
export function controlled(
    initial: FormDataConvertible,
    field: (props: Contract) => ReactElement,
    extra: Partial<Contract> = {},
) {
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    let set: (value: FormDataConvertible) => void = () => {};
    function Store() {
        const [value, setValue] = useState(initial);
        set = setValue;
        const write = (next: FormDataConvertible) => {
            onChange(next);
            setValue(next);
        };
        return field({ value, onChange: write, id: 'title', disabled: false, ...extra });
    }
    render(<Store />);
    return { onChange, set: (value: FormDataConvertible) => act(() => set(value)) };
}

// The registry's controls are 32 px whatever the density; the token beside the registry's height wins in the
// stylesheet, so a field is 28 px in the compact density and 44 px on a coarse pointer, as the list's controls are.
export function field(value: FormDataConvertible, draw: (props: Contract) => ReactElement) {
    render(draw({ value, onChange: () => {}, id: 'title', disabled: false }));
}

export const classes = (element: Element | null) => element?.className.split(' ') ?? [];
