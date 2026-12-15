import type { FormDataConvertible } from '@inertiajs/core';
import type { FieldBase } from './contract.gen';

// The renderer has already folded `requiredOn` and a `requiredWhen` that holds into `required`.
export function showsRequiredMark(component: Pick<FieldBase, 'required' | 'withoutRequiredMark' | 'hiddenLabel'>) {
    return component.required && !component.withoutRequiredMark && !component.hiddenLabel;
}

// By Unicode code point, as the server's length rule counts, so that an emoji counts once.
export function characterCount(value: FormDataConvertible | undefined): number {
    return typeof value === 'string' ? Array.from(value).length : 0;
}

// A View page validates nothing.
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
