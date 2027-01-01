import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { render } from '@testing-library/react';
import { useState, type ComponentType, type ReactElement } from 'react';
import { FieldFrame } from '@/components/fields/field-frame';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

type Contract = Omit<FieldProps<unknown>, 'component'>;

// A control as a form draws it, within its field's frame.
export function framed<Props extends FieldProps<FieldBase>>(
    Control: ComponentType<Props>,
    frame: { group?: boolean } = {},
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

// Holds the value in state, as the form store does.
export function controlled(initial: FormDataConvertible, field: (props: Contract) => ReactElement) {
    function Store() {
        const [value, setValue] = useState(initial);
        return field({ value, onChange: setValue, id: 'title', disabled: false });
    }
    render(<Store />);
}
