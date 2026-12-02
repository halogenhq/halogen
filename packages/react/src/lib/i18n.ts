import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import type catalog from '../../../../crates/halogen/resources/lang/en.json';
import type { SharedData } from '@/types';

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
 * `key.one`, or else `key.other`. Use it where hooks can't run, such as in a page's `layout`.
 */
export function translator({ panel, translations }: Partial<Pick<SharedData, 'panel' | 'translations'>>): Translator {
    const rules = new Intl.PluralRules(panel?.locale ?? 'en');
    const messages = translations ?? {};
    return (key, replacements = {}) => {
        const { count } = replacements;
        const forms = typeof count === 'number' ? [`${key}.${rules.select(count)}`, `${key}.other`] : [];
        const message = [key, ...forms].map((candidate) => messages[candidate]).find((found) => found !== undefined);
        return replace(message ?? key, replacements);
    };
}

/** The `t()` of the current page. */
export function useTranslator(): Translator {
    const { panel, translations } = usePage().props;
    return useMemo(() => translator({ panel, translations }), [panel?.locale, translations]);
}

/** Replaces each `:name` with its value, in one pass, as the server does. An unknown `:name` stays as it is. */
function replace(message: string, replacements: Replacements) {
    return message.replace(/:(\w+)/g, (placeholder, name: string) =>
        Object.hasOwn(replacements, name) ? String(replacements[name]) : placeholder,
    );
}
