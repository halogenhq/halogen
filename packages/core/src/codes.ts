/** @module @internal */

import type { CodeKind, OptionsSource, SelectOption } from './contract.gen';
import { capitalized } from './i18n';

// `Intl` has no names of time zones' places.
const types = { country: 'region', currency: 'currency', language: 'language' } as const;

const displays = new Map<string, Intl.DisplayNames>();

// In `locale`, as in "Vietnam" for the country `VN`, "Vietnamese Dong (VND)" and "Asia/Ho Chi Minh (GMT+7)". Each
// engine names codes of its own, so one that it has no name of shows as it is. A name that another of `among` shares
// takes its code too, as "Akan (tw)" beside `ak`.
export function codeName(kind: CodeKind, code: string, locale: string, among: string[] = []): string {
    if (kind === 'timeZone') return zoneName(code, locale);
    const name = nameOf(kind, code, locale);
    if (!name) return code;
    if (kind === 'currency') return `${name} (${code})`;
    return among.some((other) => other !== code && nameOf(kind, other, locale) === name) ? `${name} (${code})` : name;
}

type CodeOptions = { preferred: SelectOption[]; others: SelectOption[] };

// The preferred codes in the host's order, and the others by their names, with those that have none last.
export function codeOptions({ kind, codes, preferred = [] }: OptionsSource, locale: string): CodeOptions {
    const names = new Map(codes.map((code) => [code, codeName(kind, code, locale)]));
    const counts = new Map<string, number>();
    for (const name of names.values()) counts.set(name, (counts.get(name) ?? 0) + 1);
    // As `codeName` writes it among the others, whose names are read once here.
    const option = (code: string): SelectOption => {
        const name = names.get(code) ?? codeName(kind, code, locale);
        return { value: code, label: (counts.get(name) ?? 0) > 1 ? `${name} (${code})` : name };
    };
    const { compare } = new Intl.Collator(locale);
    const isUnnamed = ({ value, label }: SelectOption) => Number(kind !== 'timeZone' && value === label);
    return {
        preferred: preferred.map(option),
        others: codes
            .filter((code) => !preferred.includes(code))
            .map(option)
            .sort((one, other) => isUnnamed(one) - isUnnamed(other) || compare(one.label, other.label)),
    };
}

function nameOf(kind: keyof typeof types, code: string, locale: string): string | undefined {
    const key = `${kind} ${locale}`;
    const display =
        displays.get(key) ??
        new Intl.DisplayNames(locale, { type: types[kind], languageDisplay: 'standard', fallback: 'none' });
    displays.set(key, display);
    try {
        const name = display.of(code);
        return name && capitalized(name, locale);
    } catch {
        // `of` takes no text of another form, as a country's name in full.
        return undefined;
    }
}

function zoneName(zone: string, locale: string): string {
    try {
        const offset = new Intl.DateTimeFormat(locale, { timeZone: zone, timeZoneName: 'shortOffset' })
            .formatToParts()
            .find(({ type }) => type === 'timeZoneName');
        return `${zone.replaceAll('_', ' ')} (${offset?.value})`;
    } catch {
        return zone;
    }
}
