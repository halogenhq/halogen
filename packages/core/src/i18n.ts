import type catalog from '../lang/en.json';
import type { SharedProps } from './contract.gen';

type PluralCategory = Exclude<Intl.LDMLPluralRule, 'other'>;
type CatalogKey = keyof typeof catalog;

/** A key of Halogen's `en` catalog. A plural message goes by its key without the `.one` or `.other` of its forms. */
export type MessageKey = CatalogKey extends infer Key
    ? Key extends `${infer Base}.other`
        ? Base
        : Key extends `${string}.${PluralCategory}`
          ? never
          : Key
    : never;

/** The values of a message's `:name` placeholders. A `count` also picks the form of a plural message. */
export type Replacements = Record<string, string | number>;

export type Translator = (key: MessageKey, replacements?: Replacements) => string;

/**
 * The `t()` of a page's shared props: a message of the catalog that the server shares for the page's locale, with
 * its placeholders replaced. A plural message takes the form of `count`'s CLDR plural category in the locale, such as
 * `key.one`, or else `key.other`.
 */
export function translator({ panel, translations }: Partial<Pick<SharedProps, 'panel' | 'translations'>>): Translator {
    const rules = new Intl.PluralRules(panel?.locale ?? 'en');
    const messages = translations ?? {};
    return (key, replacements = {}) => {
        const { count } = replacements;
        const forms = typeof count === 'number' ? [`${key}.${rules.select(count)}`, `${key}.other`] : [];
        const message = [key, ...forms].map((candidate) => messages[candidate]).find((found) => found !== undefined);
        return replace(message ?? key, replacements);
    };
}

/**
 * The name of the language of the BCP 47 tag `locale` in that language, as a language switcher lists it, such as
 * "Tiếng Việt" for `vi`, with its first letter in capitals as a menu item starts, or the tag itself where the browser
 * names no such language.
 */
export function localeName(locale: string): string {
    const name = new Intl.DisplayNames([locale], { type: 'language' }).of(locale) ?? locale;
    return name.charAt(0).toLocaleUpperCase(locale) + name.slice(1);
}

/** Replaces each `:name` with its value, in one pass, as the server does. An unknown `:name` stays as it is. */
function replace(message: string, replacements: Replacements) {
    return message.replace(/:(\w+)/g, (placeholder, name: string) =>
        Object.hasOwn(replacements, name) ? String(replacements[name]) : placeholder,
    );
}
