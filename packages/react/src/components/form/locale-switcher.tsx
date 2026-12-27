import { localeMarks, requiredLocales, type ContentLocale, type FormLocales, type FormStore } from '@halogenhq/core';
import { addressInLocale, startingLocale } from '@halogenhq/core/content-locales';
import { router, usePage } from '@inertiajs/react';
import { CircleAlertIcon } from 'lucide-react';
import { useEffect } from 'react';
import { RequiredMark } from '@/components/fields/field-label';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { useFormSelector } from '@/hooks/use-form-store';
import { useTranslator } from '@/lib/i18n';

type Mark = 'errors' | 'missing' | 'none';

// The content locale that the form's translatable fields show, with a mark on each locale that has an error or a field
// without a value, and on each that needs one. A switch keeps every locale's unsaved input and sends nothing. A page's own form, `inAddress`, keeps
// the locale in the page's `?locale=`, as a View page's entries do, so that a reload, the relation managers' tables and
// their modals show the same one.
export function LocaleSwitcher({ store, inAddress = false }: { store: FormStore; inAddress?: boolean }) {
    const locales = useFormSelector(store, (form) => form.locales);
    const locale = useFormSelector(store, (form) => form.locale);
    const { url } = usePage();
    useEffect(() => {
        if (!inAddress || !locales || locale === null || locale === startingLocale(locales, url)) return;
        router.replace({ url: addressInLocale(url, locale), preserveScroll: true, preserveState: true });
    }, [inAddress, locale, locales, url]);
    // One word a locale, in the switcher's order, so that a list of the same marks is the same.
    const marks = useFormSelector(store, (form) => {
        if (!form.locales) return [];
        const marked = localeMarks(form.fields, form.values, form.errors, form.states, form.locales);
        return form.locales.available.map(({ code }): Mark => {
            const mark = marked.get(code);
            return mark?.errors ? 'errors' : mark?.missing ? 'missing' : 'none';
        });
    });
    const required = useFormSelector(store, (form) =>
        form.locales ? requiredLocales(form.fields, form.states, form.operation, form.locales) : [],
    );
    if (!locales || locale === null) return null;
    return (
        <ContentLocaleSwitcher
            locales={locales.available}
            value={locale}
            onChange={store.setLocale}
            marks={marks}
            required={required}
        />
    );
}

// The server reads a View page's translatable entries in the page's `?locale=`, so a switch visits the page in another.
export function InfolistLocaleSwitcher({ locales }: { locales: FormLocales }) {
    const { url } = usePage();
    return (
        <ContentLocaleSwitcher
            locales={locales.available}
            value={startingLocale(locales, url) ?? locales.active}
            onChange={(locale) =>
                router.visit(addressInLocale(url, locale), { preserveScroll: true, preserveState: true, replace: true })
            }
        />
    );
}

// The content locale that a list's or an infolist's translatable values show, which the server reads them in.
export function ContentLocaleSwitcher({
    locales,
    value,
    onChange,
    marks = [],
    required = [],
}: {
    locales: readonly ContentLocale[];
    value: string;
    onChange: (locale: string) => void;
    marks?: readonly Mark[];
    // The codes of those that a field needs a value in.
    required?: readonly string[];
}) {
    const t = useTranslator();
    return (
        <div data-halogen-locale-switcher="" className="flex items-center gap-2">
            <span className="text-sm text-muted-foreground">{t('forms.locales.label')}</span>
            <Segmented aria-label={t('forms.locales.label')} size="sm" value={value} onValueChange={onChange}>
                {locales.map(({ code, label }, index) => {
                    const mark = marks[index];
                    const isRequired = required.includes(code);
                    const locale = isRequired ? t('forms.locales.required', { locale: label }) : label;
                    const status =
                        mark === 'errors'
                            ? t('forms.locales.has_errors', { locale })
                            : mark === 'missing'
                              ? t('forms.locales.missing', { locale })
                              : locale;
                    return (
                        <NameTip
                            key={code}
                            name={status}
                            render={
                                <Segment
                                    value={code}
                                    className="h-7 text-muted-foreground aria-pressed:text-foreground"
                                />
                            }
                        >
                            {label}
                            {isRequired && <RequiredMark />}
                            {mark === 'errors' ? <CircleAlertIcon aria-hidden className="text-destructive" /> : null}
                            {mark === 'missing' ? (
                                <span
                                    aria-hidden
                                    className="size-1.5 rounded-full bg-muted-foreground forced-colors:bg-[CanvasText]"
                                />
                            ) : null}
                        </NameTip>
                    );
                })}
            </Segmented>
        </div>
    );
}
