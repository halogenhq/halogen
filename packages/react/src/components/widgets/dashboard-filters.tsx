import { colorClass, type Dashboard, type FormValues, type OptionLabels, type ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { FormRenderer } from '@/components/form/form-renderer';
import { FilterButton } from '@/components/patterns/filter-button';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useFormStore } from '@/hooks/use-form-store';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = {
    dashboard: Dashboard;
    // Validated, or the request's own values when they are invalid.
    values: FormValues;
    errors: Record<string, string>;
    optionLabels?: OptionLabels;
};

// The row of filters under the page header's title, which the server validates from the query string before any widget
// reads them.
export function DashboardFilters(props: Props) {
    const t = useTranslator();
    const [resetCount, setResetCount] = useState(0);
    return (
        <FiltersForm key={JSON.stringify([props.values, resetCount])} {...props} inline>
            <SubmitButton>{t('widgets.filters.apply')}</SubmitButton>
            <Button
                type="button"
                variant="outline"
                className={cn('h-control', controlSurface)}
                onClick={() => visit(props.dashboard, {}, () => setResetCount((count) => count + 1))}
            >
                {t('widgets.filters.reset')}
            </Button>
        </FiltersForm>
    );
}

// The filters behind a button, in a popover or a phone's sheet, which closes once they apply.
export function DashboardFilterTrigger(props: Props) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const [open, setOpen] = useState(false);
    const active = Object.values(applied(props.values)).length;
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <Popover presentation={phone ? 'sheet' : 'popover'} open={open} onOpenChange={setOpen}>
                <PopoverTrigger render={<FilterButton count={active} className="self-start" />} />
                <PopoverContent align="start" className="responsive-dialog w-80">
                    <div className="flex items-center justify-between gap-2">
                        <PopoverTitle>{t('table.filters.label')}</PopoverTitle>
                        {active > 0 && (
                            <Button
                                variant="ghost"
                                size="sm"
                                onClick={() => visit(props.dashboard, {}, () => setOpen(false))}
                            >
                                {t('table.filters.reset')}
                            </Button>
                        )}
                    </div>
                    <FiltersForm key={JSON.stringify(props.values)} {...props} onApplied={() => setOpen(false)}>
                        <Button type="submit" className={cn('h-control self-end', colorClass('primary', 'solid'))}>
                            {t('widgets.filters.apply')}
                        </Button>
                    </FiltersForm>
                </PopoverContent>
            </Popover>
        </div>
    );
}

function visit(dashboard: Dashboard, filters: FormValues, onApplied?: () => void) {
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
    const store = useFormStore({ components: form.components, operation: 'create', record: values as ResourceRecord });
    const fields = (
        <FormRenderer
            store={{ ...store, errors: { ...errors, ...store.errors } }}
            resourceUrl={dashboard.url}
            optionLabels={optionLabels}
            columns={form.columns}
            row={inline}
        />
    );

    return (
        <form
            aria-label={t('widgets.filters.label')}
            noValidate
            className={inline ? 'flex min-w-0 flex-wrap items-end gap-x-field-x gap-y-field' : undefined}
            onSubmit={(event) => {
                event.preventDefault();
                visit(dashboard, applied(store.submitted), onApplied);
            }}
        >
            {inline ? (
                <>
                    {fields}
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
function applied(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}
