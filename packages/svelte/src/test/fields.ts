import type { FieldBase, FieldProps } from '@halogenhq/core';
import type { FormDataConvertible } from '@inertiajs/core';
import { tick } from 'svelte';
import { vi } from 'vitest';
import { box, draw } from '@/test/draw.svelte';
import type { Drawn } from '@/test/parts';

export const base: FieldBase = { name: 'title', label: 'Title', required: false };

export const picker = { ...base, inputWidth: '10rem' };
export const native = { ...picker, native: true };

export const options = [
    { value: 'draft', label: 'Draft' },
    { value: 'published', label: 'Published' },
];

export type Contract = Omit<FieldProps<unknown>, 'component'>;

// Holds the value, as the form store does. `onChange` records what the field writes, and `set` writes a value from
// elsewhere, as a reset does.
export function controlled(
    initial: FormDataConvertible,
    field: (props: Contract) => Drawn,
    extra: Partial<Contract> = {},
) {
    const onChange = vi.fn<(value: FormDataConvertible) => void>();
    const value = box(initial);
    const write = (next: FormDataConvertible) => {
        onChange(next);
        value.current = next;
    };
    draw(() => field({ value: value.current, onChange: write, id: 'title', disabled: false, ...extra }));
    const set = (next: FormDataConvertible) => {
        value.current = next;
        return tick();
    };
    return { onChange, set };
}

// The registry's controls are 32 px whatever the density; the token beside the registry's height wins in the
// stylesheet, so a field is 28 px in the compact density and 44 px on a coarse pointer, as the list's controls are.
export function field(value: FormDataConvertible, node: (props: Contract) => Drawn) {
    draw(() => node({ value, onChange: () => {}, id: 'title', disabled: false }));
}

export const classes = (element: Element | null) => element?.className.split(' ') ?? [];
