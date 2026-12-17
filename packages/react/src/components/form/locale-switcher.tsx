import { localeMarks, type FormStore } from '@halogenhq/core';
import { CircleAlertIcon } from 'lucide-react';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import { useFormSelector } from '@/hooks/use-form-store';
import { useTranslator } from '@/lib/i18n';

// The content locale that the form's translatable fields show, with a mark on each locale that has an error or a field
// without a value. A switch keeps every locale's unsaved input and sends nothing.
export function LocaleSwitcher({ store }: { store: FormStore }) {
    const t = useTranslator();
    const locales = useFormSelector(store, (form) => form.locales);
    const locale = useFormSelector(store, (form) => form.locale);
    // One word a locale, in the switcher's order, so that a list of the same marks is the same.
    const marks = useFormSelector(store, (form) => {
        if (!form.locales) return [];
        const marked = localeMarks(form.fields, form.values, form.errors, form.states, form.locales);
        return form.locales.available.map(({ code }) => {
            const mark = marked.get(code);
            return mark?.errors ? 'errors' : mark?.missing ? 'missing' : 'none';
        });
    });
    if (!locales || locale === null) return null;
    return (
        <div data-halogen-locale-switcher="" className="flex items-center gap-2">
            <span className="text-sm text-muted-foreground">{t('forms.locales.label')}</span>
            <ToggleGroup
                aria-label={t('forms.locales.label')}
                variant="outline"
                size="sm"
                spacing={0}
                deselectable={false}
                value={[locale]}
                onValueChange={([next]) => {
                    if (next !== undefined) store.setLocale(next);
                }}
            >
                {locales.available.map(({ code, label }, index) => {
                    const mark = marks[index];
                    const status =
                        mark === 'errors'
                            ? t('forms.locales.has_errors', { locale: label })
                            : mark === 'missing'
                              ? t('forms.locales.missing', { locale: label })
                              : label;
                    return (
                        <ToggleGroupItem key={code} value={code} aria-label={status} title={status}>
                            {label}
                            {mark === 'errors' ? <CircleAlertIcon aria-hidden className="text-destructive" /> : null}
                            {mark === 'missing' ? (
                                <span aria-hidden className="size-1.5 rounded-full bg-muted-foreground" />
                            ) : null}
                        </ToggleGroupItem>
                    );
                })}
            </ToggleGroup>
        </div>
    );
}
