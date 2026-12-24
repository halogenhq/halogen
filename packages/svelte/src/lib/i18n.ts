import type { Translator } from '@halogenhq/core';
import { useLocale } from '@/lib/panel-context.svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// Reads the panel's messages each time it runs, so a template that calls it follows a change of locale. Where no
// component runs, such as in a page's `layout`, use core's `translator`.
export function useTranslator(): Translator {
    const locale = useLocale();
    return (key, replacements) => locale.current.t(key, replacements);
}

// The messages' own, in which a country, a currency or a language is named.
export function useLanguage(): Current<string> {
    const locale = useLocale();
    return {
        get current() {
            return locale.current.language;
        },
    };
}

// The rest of the panel mirrors through logical utilities and UI SDK's own reading of the direction. This is for a
// primitive that takes a physical side, as the sidebar does.
export function useDirection(): Current<'ltr' | 'rtl'> {
    const locale = useLocale();
    return {
        get current() {
            return locale.current.direction;
        },
    };
}
