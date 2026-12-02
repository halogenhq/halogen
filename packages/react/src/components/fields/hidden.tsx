import type { FormDataConvertible } from '@inertiajs/core';
import type { FieldProps, Hidden } from '@/types';

/**
 * A hidden input that carries the value as JSON, so that a column of any type gets back the value it started with:
 * the record's, or the field's `default`. Without either, the field submits nothing.
 */
export function HiddenField({ component, value }: FieldProps<Hidden>) {
    if (value === undefined) return null;
    return <input type="hidden" name={component.name} value={JSON.stringify(value)} />;
}

/** Decodes the JSON that the input carries. */
export function transform(_component: Hidden, value: FormDataConvertible): FormDataConvertible {
    if (typeof value !== 'string') return value;
    try {
        return JSON.parse(value) as FormDataConvertible;
    } catch {
        return value;
    }
}
