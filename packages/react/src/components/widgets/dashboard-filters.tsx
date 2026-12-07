import type { Dashboard, FormStoreValues, OptionLabels, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { FilterIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { FormRenderer } from '@/components/form-renderer';
import { AliasedIcon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from '@/components/ui/dialog';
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
 * The dashboard's filters form, which applies its values through the dashboard's query string, as `filters[from]`,
 * where the server validates them before any widget reads them. A visit reloads the page's widgets and keeps the form.
 * A relationship select searches its options at the dashboard's own URL.
 */
export function DashboardFilters(props: Props) {
    const t = useTranslator();
    return (
        <FiltersForm {...props} className="rounded-lg border bg-card p-4">
            {(reset) => (
                <div className="flex gap-2">
                    <Button type="submit">{t('widgets.filters.apply')}</Button>
                    <Button type="button" variant="outline" onClick={reset}>
                        {t('widgets.filters.reset')}
                    </Button>
                </div>
            )}
        </FiltersForm>
    );
}

/**
 * The dashboard's filters in a modal behind a Filters button in its header, which counts the filters that apply. The
 * modal applies them as the form above the widgets does, and closes.
 */
export function DashboardFiltersDialog(props: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(false);
    const active = Object.values(applied(props.values)).length;
    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <Button variant="outline" aria-haspopup="dialog" onClick={() => setOpen(true)}>
                <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
                {t('widgets.filters.label')}
                {active > 0 && (
                    <Badge variant="secondary" className="h-5 min-w-5 px-1">
                        <span aria-hidden="true">{active}</span>
                        <span className="sr-only">{t('table.filters.active', { count: active })}</span>
                    </Badge>
                )}
            </Button>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{t('widgets.filters.label')}</DialogTitle>
                </DialogHeader>
                <FiltersForm {...props} onApplied={() => setOpen(false)}>
                    {(reset) => (
                        <DialogFooter>
                            <Button type="button" variant="outline" onClick={reset}>
                                {t('widgets.filters.reset')}
                            </Button>
                            <Button type="submit">{t('widgets.filters.apply')}</Button>
                        </DialogFooter>
                    )}
                </FiltersForm>
            </DialogContent>
        </Dialog>
    );
}

type FormProps = Props & {
    className?: string;
    onApplied?: () => void;
    /** The form's buttons, given the function that resets the filters. */
    children: (reset: () => void) => ReactNode;
};

function FiltersForm({ dashboard, values, errors, optionLabels, className, onApplied, children }: FormProps) {
    const t = useTranslator();
    const form = dashboard.filters!;
    const store = useFormStore(form.components, 'create', values as ResourceRecord);
    const visit = (filters: FormStoreValues) => {
        router.get(dashboard.url, { filters }, { preserveState: true, preserveScroll: true });
        onApplied?.();
    };

    return (
        <form
            aria-label={t('widgets.filters.label')}
            noValidate
            onSubmit={(event) => {
                event.preventDefault();
                visit(applied(store.submitted));
            }}
            className={className}
        >
            <FieldGroup>
                <FormRenderer
                    store={{ ...store, errors: { ...errors, ...store.errors } }}
                    resourceUrl={dashboard.url}
                    optionLabels={optionLabels}
                    columns={form.columns}
                />
                {children(() => visit({}))}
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
