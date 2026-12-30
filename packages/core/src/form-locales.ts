import type { FormDataConvertible } from '@inertiajs/core';
import type { FormField } from './components';
import type { FieldState } from './expr';
import { isObject } from './json';
import type { FormValues } from './form-values';
import type { ContentLocale, FormLocales, Operation } from './contract.gen';
import type { Translator } from './i18n';

// A translatable field's value is the map of every content locale's, of which the form shows one or two.
export function isTranslatable(field: FormField): boolean {
    return 'translatable' in field && field.translatable === true;
}

export function translatableNames(fields: readonly FormField[]): string[] {
    return fields.filter(isTranslatable).map(({ name }) => name);
}

// The locale that a page opens in: the one that its address names with `?locale=`, when the form offers it, and else
// the one that the server chose, the reader's own or the panel's first.
export function startingLocale(locales: FormLocales | undefined, address: string): string | null {
    if (!locales) return null;
    const asked = new URL(address, 'http://localhost').searchParams.get('locale');
    const offered = locales.available.find(({ code }) => code.toLowerCase() === asked?.toLowerCase());
    return offered?.code ?? locales.active;
}

// The value that the field shows in `locale`, as it shows a value that its map lacks.
export function inLocaleOf(value: FormDataConvertible | undefined, locale: string): unknown {
    return isObject(value) ? value[locale] : undefined;
}

export function withLocaleValue(
    value: FormDataConvertible | undefined,
    locale: string,
    next: FormDataConvertible,
): FormDataConvertible {
    return { ...(isObject(value) ? (value as Record<string, FormDataConvertible>) : {}), [locale]: next };
}

type LocaleMark = { errors: boolean; missing: boolean };

// What the switcher tells of each locale: that a field has an error in it, or that a field the form shows has no value
// in it.
/** @internal */
export function localeMarks(
    fields: readonly FormField[],
    values: FormValues,
    errors: Readonly<Record<string, string>>,
    states: ReadonlyMap<string, FieldState>,
    locales: FormLocales,
): Map<string, LocaleMark> {
    const shown = fields.filter((field) => isTranslatable(field) && !states.get(field.name)?.hidden);
    return new Map(
        locales.available.map(({ code }) => [
            code,
            {
                errors: shown.some(({ name }) => Object.hasOwn(errors, `${name}.${code}`)),
                missing: shown.some(({ name }) => isBlank(inLocaleOf(values[name], code))),
            },
        ]),
    );
}

// The locales that a required field which the form shows needs a value in: those that the field names, or else the form's
// first. A field that shows no required mark marks no locale.
/** @internal */
export function requiredLocales(
    fields: readonly FormField[],
    states: ReadonlyMap<string, FieldState>,
    operation: Operation,
    { available }: FormLocales,
): string[] {
    if (operation === 'view') return [];
    const needed = new Set(
        fields.flatMap((field) => {
            const state = states.get(field.name);
            if (!isTranslatable(field) || state?.hidden || field.withoutRequiredMark) return [];
            if (!field.required && !field.requiredOn?.includes(operation) && !state?.required) return [];
            return localesNeeded(field, available);
        }),
    );
    return available.flatMap(({ code }) => (needed.has(code) ? [code] : []));
}

function localesNeeded(field: FormField, available: readonly ContentLocale[]): string[] {
    return field.requiredLocales ?? available.slice(0, 1).map(({ code }) => code);
}

// A translatable field as the form draws it in the locale that it shows: marked as required only where that locale needs
// a value, and named after the locale while the form shows the field in a second one too.
/** @internal */
export function inShownLocale<C extends FormField>(
    component: C,
    [locales, locale, secondLocale]: ShownLocales,
    t: Translator,
): C {
    const shown = locales?.available.find(({ code }) => code === locale);
    if (!locales || !shown || !isTranslatable(component)) return component;
    const required = component.required && localesNeeded(component, locales.available).includes(shown.code);
    if (secondLocale === null && required === component.required) return component;
    const label =
        secondLocale === null
            ? component.label
            : t('forms.locales.field', { label: component.label, locale: shown.label });
    return { ...component, label, required };
}

// What `inShownLocale` reads of the form, as a list, which counts as the same while its items are.
type ShownLocales = readonly [locales: FormLocales | undefined, locale: string | null, secondLocale: string | null];

/** @internal */
export function shownLocales({
    locales,
    locale,
    secondLocale,
}: {
    locales: FormLocales | undefined;
    locale: string | null;
    secondLocale: string | null;
}): ShownLocales {
    return [locales, locale, secondLocale];
}

function isBlank(value: unknown): boolean {
    return value === undefined || value === null || (typeof value === 'string' && value.trim() === '');
}
