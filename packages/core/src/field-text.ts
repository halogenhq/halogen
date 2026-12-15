import type { FormDataConvertible } from '@inertiajs/core';
import type { FieldBase } from './contract.gen';

/**
 * Whether the field's label shows the required mark: the page requires a value, through `required`, `requiredOn` or a
 * `requiredWhen` that holds, which the renderer has already folded into `required`, and the field neither opts out with
 * `withoutRequiredMark` nor hides its label.
 */
export function showsRequiredMark(component: Pick<FieldBase, 'required' | 'withoutRequiredMark' | 'hiddenLabel'>) {
    return component.required && !component.withoutRequiredMark && !component.hiddenLabel;
}

/**
 * How many characters `value` holds, as the server's `max_length` counts them: by Unicode code point, so that an emoji
 * counts once. A value that isn't text counts none.
 */
export function characterCount(value: FormDataConvertible | undefined): number {
    return typeof value === 'string' ? Array.from(value).length : 0;
}

/**
 * Whether leaving the field sends a Precognition request that validates it: its `liveValidation` says so, and the page
 * edits the record rather than showing it.
 */
export function validatesOnBlur(component: Pick<FieldBase, 'liveValidation'>, operation: 'create' | 'edit' | 'view') {
    return !!component.liveValidation && operation !== 'view';
}

// A repeater's field has an error when one of its items does, as `name.0.title`.
export function hasError(errors: Record<string, string>, name: string) {
    return !!errors[name] || Object.keys(errors).some((key) => key.startsWith(`${name}.`));
}

export function descriptionId(id: string) {
    return `${id}-description`;
}

export function hintId(id: string) {
    return `${id}-hint`;
}

export function errorId(id: string) {
    return `${id}-error`;
}
