import type catalog from '@halogenhq/core/lang/en.json';
import { catalogAt } from './catalog';
import type { SharedProps } from './contract.gen';

type PluralCategory = Exclude<Intl.LDMLPluralRule, 'other'>;
type CatalogKey = keyof typeof catalog;

// A plural message goes by its key without the `.one` or `.other` of its forms.
export type MessageKey = CatalogKey extends infer Key
    ? Key extends `${infer Base}.other`
        ? Base
        : Key extends `${string}.${PluralCategory}`
          ? never
          : Key
    : never;

// A `count` also picks the form of a plural message.
export type Replacements = Record<string, string | number>;

export type Translator = (key: MessageKey, replacements?: Replacements) => string;

// The part of a page's shared props that its `t()` reads.
type Localized = { panel?: Partial<Pick<SharedProps['panel'], 'locale' | 'catalogUrl'>> };

// What the panel's words, numbers and dates are written in.
export type Locale = {
    t: Translator;
    language: string;
    timeZone: string;
    formattingLocale: string;
    direction: 'ltr' | 'rtl';
};

// Reads the messages that `loadCatalog` loaded for the page. A plural message takes the form of `count`'s CLDR plural
// category in the locale, such as `key.one`, or else `key.other`.
export function translator({ panel }: Localized): Translator {
    const rules = new Intl.PluralRules(panel?.locale ?? 'en');
    const messages = catalogAt(panel?.catalogUrl);
    return (key, replacements = {}) => {
        const { count } = replacements;
        const forms = typeof count === 'number' ? [`${key}.${rules.select(count)}`, `${key}.other`] : [];
        const message = [key, ...forms].map((candidate) => messages[candidate]).find((found) => found !== undefined);
        return replacePlaceholders(message ?? key, replacements);
    };
}

// The direction that the messages are written in.
export function directionOf(t: Translator): 'ltr' | 'rtl' {
    return t('layout.direction') === 'rtl' ? 'rtl' : 'ltr';
}

// What the panel's words, numbers and dates are written in on a page of `panel`.
export function localeOf(
    panel: Pick<SharedProps['panel'], 'locale' | 'catalogUrl' | 'timezone' | 'formattingLocale'>,
): Locale {
    const t = translator({ panel });
    return {
        t,
        language: panel.locale,
        timeZone: panel.timezone,
        formattingLocale: panel.formattingLocale,
        direction: directionOf(t),
    };
}

// How long a limit is, as a sentence has it: "50 seconds", "15 minutes" or "2 hours".
export function describeSeconds(seconds: number, language: string): string {
    const unit = seconds < 120 ? 'second' : seconds % 3600 === 0 ? 'hour' : 'minute';
    const format = new Intl.NumberFormat(language, { style: 'unit', unit, unitDisplay: 'long' });
    return format.format(Math.round(seconds / { second: 1, minute: 60, hour: 3600 }[unit]));
}

// In that language itself, as a language switcher lists it, such as "Tiếng Việt" for `vi`, or the tag where the browser
// names no such language.
export function localeName(locale: string): string {
    return capitalized(new Intl.DisplayNames([locale], { type: 'language' }).of(locale) ?? locale, locale);
}

// `Intl` gives a name as it reads within a sentence, such as the "vietnamien" of French.
export function capitalized(name: string, locale: string): string {
    return name.charAt(0).toLocaleUpperCase(locale) + name.slice(1);
}

// In one pass, as the server does. An unknown `:name` stays as it is.
export function replacePlaceholders(message: string, replacements: Replacements) {
    return message.replace(/:(\w+)/g, (placeholder, name: string) =>
        Object.hasOwn(replacements, name) ? String(replacements[name]) : placeholder,
    );
}
