import { translator, type Translator } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';

/** The `t()` of the current page. Where hooks can't run, such as in a page's `layout`, use core's `translator`. */
export function useTranslator(): Translator {
    const { panel, translations } = usePage().props;
    return useMemo(() => translator({ panel, translations }), [panel?.locale, translations]);
}

/**
 * The page's writing direction, which its catalog's `layout.direction` sets, as `<html dir>` follows it. The rest of
 * the panel mirrors through logical utilities and UI SDK's own reading of the direction; this is for a primitive that
 * takes a physical side, as the sidebar does.
 */
export function useDirection(): 'ltr' | 'rtl' {
    return usePage().props.translations?.['layout.direction'] === 'rtl' ? 'rtl' : 'ltr';
}
