import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { h, shallowRef, type Component, type VNodeChild } from 'vue';
import FieldFrame from '@/components/fields/field-frame.vue';
import { draw } from '@/test/draw';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

type Contract = Omit<FieldProps<unknown>, 'component'>;

// A control as a form draws it, within its field's frame.
export function framed(control: Component, frame: { group?: boolean } = {}) {
    const Framed = (_: object, { attrs }: { attrs: object }) => {
        const { component, id, value, error, disabled } = attrs as FieldProps<FieldBase>;
        return h(FieldFrame, { ...frame, component, id, value, error, disabled }, () => h(control, attrs));
    };
    Framed.inheritAttrs = false;
    return Framed;
}

// Holds the value, as the form store does.
export function controlled(initial: FormDataConvertible, field: (props: Contract) => VNodeChild) {
    const value = shallowRef(initial);
    draw(() =>
        field({
            value: value.value,
            onChange: (next: FormDataConvertible) => (value.value = next),
            id: 'title',
            disabled: false,
        }),
    );
}
