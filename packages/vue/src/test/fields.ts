import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { vi } from 'vitest';
import { h, nextTick, shallowRef, type Component, type VNodeChild } from 'vue';
import FieldFrame from '@/components/fields/field-frame.vue';
import { draw } from '@/test/draw';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const picker = { ...base, inputWidth: '10rem' };
export const native = { ...picker, native: true };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

export type Contract = Omit<FieldProps<unknown>, 'component'>;

// A control as a form draws it, within its field's frame.
export function framed(control: Component, frame: { group?: boolean; labelInside?: boolean } = {}) {
    const Framed = (_: object, { attrs }: { attrs: object }) => {
        const { component, id, value, error, disabled } = attrs as FieldProps<FieldBase>;
        return h(FieldFrame, { ...frame, component, id, value, error, disabled }, () => h(control, attrs));
    };
    Framed.inheritAttrs = false;
    return Framed;
}

// Holds the value, as the form store does. `onChange` records what the field writes, and `set` writes a value from
// elsewhere, as a reset does.
export function controlled(
    initial: FormDataConvertible,
    field: (props: Contract) => VNodeChild,
    extra: Partial<Contract> = {},
) {
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    const value = shallowRef(initial);
    const write = (next: FormDataConvertible) => {
        onChange(next);
        value.value = next;
    };
    draw(() => field({ value: value.value, onChange: write, id: 'title', disabled: false, ...extra }));
    const set = (next: FormDataConvertible) => {
        value.value = next;
        return nextTick();
    };
    return { onChange, set };
}

// The registry's controls are 32 px whatever the density; the token beside the registry's height wins in the
// stylesheet, so a field is 28 px in the compact density and 44 px on a coarse pointer, as the list's controls are.
export function field(value: FormDataConvertible, node: (props: Contract) => VNodeChild) {
    draw(() => node({ value, onChange: () => {}, id: 'title', disabled: false }));
}

export const classes = (element: Element | null) => element?.className.split(' ') ?? [];
