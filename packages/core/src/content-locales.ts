/** @module @internal */

// What a page's lists, entries and switcher read of the content locales, which core's shared module leaves to the parts
// that draw them.
import { isObject } from './json';

export { startingLocale } from './form-locales';

// `address` with its `?locale=` naming `locale`, the content locale whose values the server sends a page's infolist and
// tables in.
export function addressInLocale(address: string, locale: string): string {
    const url = new URL(address, 'http://localhost');
    url.searchParams.set('locale', locale);
    return `${url.pathname}${url.search}${url.hash}`;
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
