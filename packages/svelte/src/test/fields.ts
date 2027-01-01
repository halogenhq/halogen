import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import type { Component } from 'svelte';
import FieldFrame from '@/components/fields/field-frame.svelte';
import { box, draw } from '@/test/draw.svelte';
import { component, part, type Drawn } from '@/test/parts';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

type Contract = Omit<FieldProps<unknown>, 'component'>;

// A control as a form draws it, within its field's frame.
export const framed = <Props extends FieldProps<any>>(Control: Component<Props>, frame: { group?: boolean } = {}) =>
    component((props: Props) => () => {
        const { component, id, value, error, disabled } = props;
        return part(FieldFrame, { ...frame, component, id, value, error, disabled }, () => part(Control, { ...props }));
    });

// Holds the value, as the form store does.
export function controlled(initial: FormDataConvertible, field: (props: Contract) => Drawn) {
    const value = box(initial);
    draw(() =>
        field({
            value: value.current,
            onChange: (next: FormDataConvertible) => (value.current = next),
            id: 'title',
            disabled: false,
        }),
    );
}
