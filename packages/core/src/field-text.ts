import type { FormDataConvertible } from '@inertiajs/core';
import { isBuiltin, isRelatedRecord, type FormField } from './components';
import type { Component, DateTimePicker, FieldBase, MergeTag, TextEntry, TextInput } from './contract.gen';
import { nativeText } from './date-time';
import { formatNumber } from './format';
import { formatDate } from './formatted-date';
import type { Locale } from './i18n';

// The renderer has already folded `requiredOn` and a `requiredWhen` that holds into `required`.
/** @internal */
export function showsRequiredMark(component: Pick<FieldBase, 'required' | 'withoutRequiredMark' | 'hiddenLabel'>) {
    return component.required && !component.withoutRequiredMark && !component.hiddenLabel;
}

// An account page's short form needs every field, so none is marked. A checkbox is a choice, which the rule passes over,
// and a field that may stay empty, or one in a layout, brings the marks back.
/** @internal */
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
/** @internal */
export function characterCount(field: { component?: string }, value: FormDataConvertible | undefined): number {
    if (field.component === 'RichEditor') return contentLength(value);
    return typeof value === 'string' ? codePoints(value) : 0;
}

const codePoints = (text: string) => Array.from(text).length;

// As `conformance/vectors/rich-text-lengths.json` has it. The editor's HTML escapes a quote in an attribute and every `<`
// in the text, so a tag ends at the first `>` outside its quotes, on the server too, which has no document to read it.
function contentLength(content: unknown): number {
    if (typeof content === 'string') {
        return codePoints(content.replace(/<(?:"[^"]*"|[^">])*>/g, '').replace(/&(?:#\d+|#x[\da-f]+|[a-z]+);/gi, ' '));
    }
    const { type, text, attrs, content: children } = (content ?? {}) as ContentNode;
    switch (type) {
        case 'text':
            return codePoints(text ?? '');
        case 'mention':
            return codePoints(`@${attrs?.label ?? attrs?.id ?? ''}`);
        case 'mergeTag':
            return codePoints(`{{ ${attrs?.id ?? ''} }}`);
        default:
            return (children ?? []).reduce((length, child) => length + contentLength(child), 0);
    }
}

interface ContentNode {
    type?: string;
    text?: string;
    attrs?: { id?: string; label?: string | null };
    content?: ContentNode[];
}

// A View page validates nothing.
export function validatesOnBlur(component: Pick<FieldBase, 'liveValidation'>, operation: 'create' | 'edit' | 'view') {
    return !!component.liveValidation && operation !== 'view';
}

// A repeater's field has an error when one of its items does, as `name.0.title`.
/** @internal */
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
/** @internal */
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

// The value of a field of money, of a date or of a time in a line of text, as in "$19.99" and "Mar 4, 2026", and undefined
// for any other field.
/** @internal */
export function valueText(field: Component | FormField | undefined, value: unknown, locale: Locale) {
    if (!field || !isBuiltin(field)) return;
    switch (field.component) {
        case 'TextInput':
            return amountText(field, value, locale.formattingLocale);
        case 'DateTimePicker':
        case 'TimePicker':
            return typeof value === 'string' ? dateText(field, value, locale) : undefined;
        default:
            return;
    }
}

// Out of the form, nothing says which currency a field beside it holds.
function amountText({ currency, currencyFrom, minorUnits }: TextInput, value: unknown, locale: string) {
    return currency && !currencyFrom ? (formatNumber(value, { currency, minorUnits, locale }) ?? undefined) : undefined;
}

function dateText(
    field: ({ component: 'DateTimePicker' } & DateTimePicker) | { component: 'TimePicker' },
    value: string,
    { formattingLocale: locale, timeZone }: Locale,
) {
    const isTime = field.component === 'TimePicker';
    const wall = isTime ? value : nativeText(value, field, field.timezone ?? timeZone, 19);
    const format = isTime ? 'time' : field.withoutTime ? 'date' : 'dateTime';
    // Two times of one minute read apart.
    const timeStyle = /:\d{2}:(?!00)\d{2}/.test(wall) ? 'medium' : 'short';
    return formatDate(wall, { format, locale, timeStyle })?.text;
}

// Writes the tag at the caret of a text input, over what is selected, and leaves the caret after it. The renderer hears
// it as typed text.
/** @internal */
export function typeMergeTag(input: HTMLInputElement, tag: MergeTag) {
    const end = input.value.length;
    input.setRangeText(`{{ ${tag.name} }}`, input.selectionStart ?? end, input.selectionEnd ?? end, 'end');
    input.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText' }));
}

// The ID of the title that names an option's control on its card.
/** @internal */
export function titleId(id: string) {
    return `${id}-title`;
}

/** @internal */
export function descriptionId(id: string) {
    return `${id}-description`;
}

/** @internal */
export function hintId(id: string) {
    return `${id}-hint`;
}

/** @internal */
export function errorId(id: string) {
    return `${id}-error`;
}
