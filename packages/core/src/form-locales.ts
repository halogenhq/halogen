import type { FormDataConvertible } from '@inertiajs/core';
import type { FormField } from './components';
import type { FieldState } from './expr';
import { isObject } from './json';
import type { FormValues } from './form-values';
import type { FormLocales } from './contract.gen';

// A translatable field's value is the map of every content locale's, which the form shows one locale at a time.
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

// `address` with its `?locale=` naming `locale`, the content locale whose values the server sends a page's infolist and
// tables in.
export function addressInLocale(address: string, locale: string): string {
    const url = new URL(address, 'http://localhost');
    url.searchParams.set('locale', locale);
    return `${url.pathname}${url.search}${url.hash}`;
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

// Under which a record, a row or an infolist's entry states carry the locale of each translatable value that came from the
// translation driver's fallback.
const RECORD_LOCALES = '$locales';

// The content locale that gave the translatable column's or entry's value of `name` in `values`, where the shown one had
// none, or `undefined` for a value in the shown locale.
export function fallbackLocale(values: Readonly<Record<string, unknown>>, name: string): string | undefined {
    const locales = values[RECORD_LOCALES];
    const locale = isObject(locales) ? locales[name] : undefined;
    return typeof locale === 'string' ? locale : undefined;
}

function isBlank(value: unknown): boolean {
    return value === undefined || value === null || (typeof value === 'string' && value.trim() === '');
}
