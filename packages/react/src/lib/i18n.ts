import type { Translator } from '@halogenhq/core';
import { useLocale } from '@/lib/panel-context';

// Where hooks can't run, such as in a page's `layout`, use core's `translator`.
export function useTranslator(): Translator {
    return useLocale().t;
}

// The messages' own, in which a country, a currency or a language is named.
export function useLanguage(): string {
    return useLocale().language;
}

// The rest of the panel mirrors through logical utilities and UI SDK's own reading of the direction. This is for a
// primitive that takes a physical side, as the sidebar does.
export function useDirection(): 'ltr' | 'rtl' {
    return useLocale().direction;
}
