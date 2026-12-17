import { addressInLocale, startingLocale, type FormLocales, type FormStore } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { useFormSelector } from '@/hooks/use-form-store';

// A page's form keeps the content locale that it shows in the page's `?locale=`, as a View page's entries do, so that a
// reload, the relation managers' tables and their modals show the same one. The switch sends no request.
export function useLocaleInAddress(store: FormStore, locales: FormLocales | undefined): void {
    const { url } = usePage();
    const locale = useFormSelector(store, (form) => form.locale);
    useEffect(() => {
        if (!locales || locale === null || locale === startingLocale(locales, url)) return;
        router.replace({ url: addressInLocale(url, locale), preserveScroll: true, preserveState: true });
    }, [locale, locales, url]);
}
