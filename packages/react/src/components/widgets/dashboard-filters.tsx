import type { Form, FormStoreValues, ResourceRecord } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { FormRenderer } from '@/components/form-renderer';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';

type Props = {
    form: Form;
    /** The filters as the server read them: validated, or the request's own when they are invalid. */
    values: FormStoreValues;
    /** The first error of each invalid filter, by name. */
    errors: Record<string, string>;
};

/**
 * The dashboard's filters form, which applies its values through the page's query string, as `filters[from]`, where
 * the server validates them before any widget reads them. A visit reloads the page's widgets and keeps the form.
 */
export function DashboardFilters({ form, values, errors }: Props) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const store = useFormStore(form.components, 'create', values as ResourceRecord);
    const visit = (filters: FormStoreValues) =>
        router.get(window.location.pathname, { filters }, { preserveState: true, preserveScroll: true });

    return (
        <form
            aria-label={t('widgets.filters.label')}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                visit(applied(store.submitted));
            }}
            className="rounded-lg border bg-card p-4"
        >
            <FieldGroup>
                <FormRenderer
                    store={{ ...store, errors: { ...errors, ...store.errors } }}
                    resourceUrl={panel.path}
                    columns={form.columns}
                />
                <div className="flex gap-2">
                    <Button type="submit">{t('widgets.filters.apply')}</Button>
                    <Button type="button" variant="outline" onClick={() => visit({})}>
                        {t('widgets.filters.reset')}
                    </Button>
                </div>
            </FieldGroup>
        </form>
    );
}

/** The filters that have a value, as a query string carries them: an empty one sets nothing, so that its default holds. */
function applied(values: FormStoreValues): FormStoreValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}
