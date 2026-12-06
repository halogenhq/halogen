import { translator, type Translator } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';

/** The `t()` of the current page. Where hooks can't run, such as in a page's `layout`, use core's `translator`. */
export function useTranslator(): Translator {
    const { panel, translations } = usePage().props;
    return useMemo(() => translator({ panel, translations }), [panel?.locale, translations]);
}
