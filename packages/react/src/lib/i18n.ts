import { translator, type Translator } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';

// Where hooks can't run, such as in a page's `layout`, use core's `translator`.
export function useTranslator(): Translator {
    const { panel, translations } = usePage().props;
    // A visit brings the panel anew, which leaves the `t` as it is while the locale stays.
    const locale = panel?.locale;
    return useMemo(() => translator({ panel: locale ? { locale } : undefined, translations }), [locale, translations]);
}

// The rest of the panel mirrors through logical utilities and UI SDK's own reading of the direction. This is for a
// primitive that takes a physical side, as the sidebar does.
export function useDirection(): 'ltr' | 'rtl' {
    return usePage().props.translations?.['layout.direction'] === 'rtl' ? 'rtl' : 'ltr';
}
