import type { Dashboard, FormStoreValues, OptionLabels, ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form-renderer';
import { FilterTrigger } from '@/components/patterns/filter-trigger';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { useFormStore } from '@/lib/form-store';
import { useTranslator } from '@/lib/i18n';

type Props = {
    dashboard: Dashboard;
    // Validated, or the request's own values when they are invalid.
    values: FormStoreValues;
    errors: Record<string, string>;
    optionLabels?: OptionLabels;
};

// The page header's row of filters, which the server validates from the query string before any widget reads them.
export function DashboardFilters(props: Props) {
    const t = useTranslator();
    const [resetCount, setResetCount] = useState(0);
    return (
        <FiltersForm key={JSON.stringify([props.values, resetCount])} {...props} inline>
            <SubmitButton>{t('widgets.filters.apply')}</SubmitButton>
            <Button
                type="button"
                variant="outline"
                className={controlSurface}
                onClick={() => visit(props.dashboard, {}, () => setResetCount((count) => count + 1))}
            >
                {t('widgets.filters.reset')}
            </Button>
        </FiltersForm>
    );
}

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
            <FiltersForm key={JSON.stringify(props.values)} {...props} onApplied={() => setOpen(false)}>
                <Button type="submit" className="self-end">
                    {t('widgets.filters.apply')}
                </Button>
            </FiltersForm>
        </FilterTrigger>
    );
}

function visit(dashboard: Dashboard, filters: FormStoreValues, onApplied?: () => void) {
    router.get(dashboard.url, { filters }, { preserveState: true, preserveScroll: true });
    onApplied?.();
}

type FormProps = Props & {
    onApplied?: () => void;
    inline?: boolean;
    children: ReactNode;
};

function FiltersForm({ dashboard, values, errors, optionLabels, onApplied, inline = false, children }: FormProps) {
    const t = useTranslator();
    const form = dashboard.filters!;
    const store = useFormStore(form.components, 'create', values as ResourceRecord);
    const fields = (
        <FormRenderer
            store={{ ...store, errors: { ...errors, ...store.errors } }}
            resourceUrl={dashboard.url}
            optionLabels={optionLabels}
            columns={form.columns}
        />
    );

    return (
        <form
            aria-label={t('widgets.filters.label')}
            noValidate
            className={inline ? 'flex min-w-0 flex-1 flex-wrap items-end justify-end gap-2' : undefined}
            onSubmit={(event) => {
                event.preventDefault();
                visit(dashboard, applied(store.submitted), onApplied);
            }}
        >
            {inline ? (
                <>
                    {/* The fields' grid sizes by its container, which has no width of its own inside a flex row. */}
                    <div className="min-w-0 grow basis-lg">{fields}</div>
                    <div className="flex flex-none gap-2">{children}</div>
                </>
            ) : (
                <FieldGroup>
                    {fields}
                    {children}
                </FieldGroup>
            )}
        </form>
    );
}

// An empty filter is left out of the query string, so that its default holds.
function applied(values: FormStoreValues): FormStoreValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}
