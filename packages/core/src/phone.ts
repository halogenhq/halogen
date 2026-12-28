/** @module @internal */

import {
    AsYouType,
    getCountries,
    getCountryCallingCode,
    isSupportedCountry,
    parsePhoneNumberFromString,
    type CountryCode,
} from 'libphonenumber-js/min';
import { codeOptions } from './codes';
import type { PhoneFormat } from './contract.gen';

type PhoneCountry = { code: string; name: string; callingCode: string };

// The countries that a phone input offers: `only` in the host's order, or every country by its name in `locale`.
export function phoneCountries(only: string[] | undefined, locale: string): PhoneCountry[] {
    const { preferred, others } = codeOptions(
        { kind: 'country', codes: only ?? getCountries(), preferred: only },
        locale,
    );
    return [...preferred, ...others].flatMap(({ value, label }) =>
        isSupportedCountry(value)
            ? [{ code: value, name: label, callingCode: `+${getCountryCallingCode(value)}` }]
            : [],
    );
}

type PhoneText = {
    // The number in E.164, or a text that isn't one as it is, which the server refuses.
    value: string;
    // The country that the text names with a calling code, or `country`. Null for a number that no country has.
    country: string | null;
};

// What a user means by `text`, where a number without a calling code is one of `country`.
export function readPhone(text: string, country: string | null): PhoneText {
    const number = parse(text, country);
    const value = number ? (number.ext ? `${number.number} ext. ${number.ext}` : number.number) : text;
    const typed = new AsYouType(supported(country));
    typed.input(text);
    if (!typed.isInternational()) return { value, country };
    const code = typed.getCallingCode();
    // As the user types, a calling code that several countries share says no more than the country chosen before.
    const kept = country && code && callingCode(country) === code ? country : null;
    return { value, country: number?.country ?? typed.getCountry() ?? kept };
}

// `value` as people write it, or null where it isn't a number. Without a country, a number has no national format.
export function formatPhone(value: string, format: PhoneFormat | undefined, country: string | null = null) {
    const number = parse(value, country);
    if (!number?.isValid()) return null;
    return format === 'national' && number.country ? number.formatNational() : number.formatInternational();
}

// `text` once the user picks `country` for it. Only a calling code in the text ties it to another country.
export function movePhone(text: string, country: string): string {
    const typed = new AsYouType();
    typed.input(text);
    if (!typed.isInternational()) return text;
    const digits = typed.getChars().slice(1 + (typed.getCallingCode() ?? '').length);
    return digits ? `+${callingCode(country)}${digits}` : '';
}

// The link that calls the number of `value`, which `formatPhone` has read.
export function phoneUri(value: string): string | undefined {
    return parse(value, null)?.getURI();
}

function parse(text: string, country: string | null) {
    // `extract` would read a number out of any sentence, but without it the library refuses a link's scheme.
    const number = text.trim().replace(/^tel:/i, '');
    return parsePhoneNumberFromString(number, { defaultCountry: supported(country), extract: false });
}

function supported(country: string | null): CountryCode | undefined {
    return country && isSupportedCountry(country) ? country : undefined;
}

function callingCode(country: string) {
    return isSupportedCountry(country) ? getCountryCallingCode(country) : undefined;
}
