import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, isRelatedRecord, type FormField } from './components';
import type { Component, FieldBase, TextEntry, TextInput } from './contract.gen';

// The renderer has already folded `requiredOn` and a `requiredWhen` that holds into `required`.
export function showsRequiredMark(component: Pick<FieldBase, 'required' | 'withoutRequiredMark' | 'hiddenLabel'>) {
    return component.required && !component.withoutRequiredMark && !component.hiddenLabel;
}

// An account page's short form needs every field, so none is marked. A checkbox is a choice, which the rule passes over,
// and a field that may stay empty, or one in a layout, brings the marks back.
export function withoutRequiredMarks(components: Component[]): Component[] {
    const isNeeded = (component: Component) =>
        isBuiltin(component) &&
        (component.component === 'Checkbox' ||
            component.component === 'Hidden' ||
            ('required' in component && component.required === true));
    return components.every(isNeeded)
        ? components.map((component) =>
              'required' in component && component.required ? { ...component, withoutRequiredMark: true } : component,
          )
        : components;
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

// The errors that stay once the field at `path` changes, the same object where it had none. Its own goes, with those of
// its parts, as `tags.0`, or as `title.vi` of the `locale` that changed alone. The fields of a list's items and of a
// related record keep theirs, which go as those fields change.
export function errorsAfterChange(
    errors: Record<string, string>,
    field: FormField,
    path = field.name,
    locale: string | null = null,
): Record<string, string> {
    const holdsFields =
        isRelatedRecord(field) ||
        (isBuiltin(field) && (field.component === 'Repeater' || field.component === 'Builder'));
    const goes = (key: string) =>
        key === path || (!holdsFields && (locale ? key === `${path}.${locale}` : key.startsWith(`${path}.`)));
    const kept = Object.entries(errors).filter(([key]) => !goes(key));
    return kept.length === Object.keys(errors).length ? errors : Object.fromEntries(kept);
}

// How a View page writes a text input's value. A unit in words stands apart from its number, as in "14 min", and a symbol
// doesn't, as in "14%".
export function inputFormat({
    currency,
    minorUnits,
    prefix,
    suffix,
}: TextInput): Pick<TextEntry, 'numeric' | 'prefix' | 'suffix'> {
    return {
        numeric: currency ? { currency, minorUnits } : undefined,
        prefix,
        suffix: suffix && /^\p{L}/u.test(suffix) ? `\u00a0${suffix}` : suffix,
    };
}

// The ID of the title that names an option's control on its card.
export function titleId(id: string) {
    return `${id}-title`;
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
