import type { Dashboard, FormStoreValues, OptionLabels, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { FormRenderer } from '@/components/form-renderer';
import { FilterTrigger } from '@/components/patterns/filter-trigger';
import { Section } from '@/components/patterns/section';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';

type Props = {
    dashboard: Dashboard;
    /** The filters as the server read them: validated, or the request's own when they are invalid. */
    values: FormStoreValues;
    /** The first error of each invalid filter, by name. */
    errors: Record<string, string>;
    /** The labels of the records that the relationship selects hold, by field. */
    optionLabels?: OptionLabels;
};

/**
 * The dashboard's filters form above its widgets, which applies its values through the dashboard's query string, as
 * `filters[from]`, where the server validates them before any widget reads them. A visit reloads the page's widgets
 * and keeps the form. A relationship select searches its options at the dashboard's own URL.
 */
export function DashboardFilters(props: Props) {
    const t = useTranslator();
    return (
        <Section variant="compact">
            <FiltersForm {...props}>
                {(reset) => (
                    <div className="flex flex-wrap gap-2">
                        <Button type="submit">{t('widgets.filters.apply')}</Button>
                        <Button type="button" variant="outline" onClick={reset}>
                            {t('widgets.filters.reset')}
                        </Button>
                    </div>
                )}
            </FiltersForm>
        </Section>
    );
}

/**
 * The dashboard's filters behind a Filters button in its header (see `FilterTrigger`), which counts the filters that
 * apply. The form applies them as the one above the widgets does, and closes.
 */
export function DashboardFilterTrigger(props: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const active = Object.values(applied(props.values)).length;
    return (
        <FilterTrigger
            count={active}
            onReset={() => visit(props.dashboard, {}, () => setOpen(false))}
            open={open}
            onOpenChange={setOpen}
        >
            <FiltersForm {...props} onApplied={() => setOpen(false)}>
                {() => (
                    <Button type="submit" className="self-end">
                        {t('widgets.filters.apply')}
                    </Button>
                )}
            </FiltersForm>
        </FilterTrigger>
    );
}

/** Applies `filters` through the dashboard's query string, keeping the page's state and scroll. */
function visit(dashboard: Dashboard, filters: FormStoreValues, onApplied?: () => void) {
    router.get(dashboard.url, { filters }, { preserveState: true, preserveScroll: true });
    onApplied?.();
}

type FormProps = Props & {
    onApplied?: () => void;
    /** The form's buttons, given the function that resets the filters. */
    children: (reset: () => void) => ReactNode;
};

function FiltersForm({ dashboard, values, errors, optionLabels, onApplied, children }: FormProps) {
    const t = useTranslator();
    const form = dashboard.filters!;
    const store = useFormStore(form.components, 'create', values as ResourceRecord);

    return (
        <form
            aria-label={t('widgets.filters.label')}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                visit(dashboard, applied(store.submitted), onApplied);
            }}
        >
            <FieldGroup>
                <FormRenderer
                    store={{ ...store, errors: { ...errors, ...store.errors } }}
                    resourceUrl={dashboard.url}
                    optionLabels={optionLabels}
                    columns={form.columns}
                />
                {children(() => visit(dashboard, {}, onApplied))}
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
