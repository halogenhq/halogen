import type { Translator } from '@halogenhq/core';
import { computed, type ComputedRef } from 'vue';
import { useLocale } from '@/lib/panel-context';

// Reads the panel's messages each time it runs, so a template that calls it follows a change of locale. Where no
// component runs, such as in a page's `layout`, use core's `translator`.
export function useTranslator(): Translator {
    const locale = useLocale();
    return (key, replacements) => locale.value.t(key, replacements);
}

// The messages' own, in which a country, a currency or a language is named.
export function useLanguage(): ComputedRef<string> {
    const locale = useLocale();
    return computed(() => locale.value.language);
}

// The rest of the panel mirrors through logical utilities and UI SDK's own reading of the direction. This is for a
// primitive that takes a physical side, as the sidebar does.
export function useDirection(): ComputedRef<'ltr' | 'rtl'> {
    const locale = useLocale();
    return computed(() => locale.value.direction);
}
