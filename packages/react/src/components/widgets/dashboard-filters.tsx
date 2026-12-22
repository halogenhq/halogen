import { colorClass, type Dashboard, type FormValues, type OptionLabels, type ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { FilterButton } from '@/components/patterns/filter-button';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/ui/button';
import { FieldGroup } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { applied, FILTERS_ROW } from '@/components/widgets/dashboard-filters-loading';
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
// reads them. A phone shows the Filters button instead, so that the widgets start on the first screen.
export function DashboardFilters(props: Props) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const [resetCount, setResetCount] = useState(0);
    if (phone) return <DashboardFilterTrigger {...props} />;
    return (
        <FiltersForm key={JSON.stringify([props.values, resetCount])} {...props} inline>
            <SubmitButton variant="outline">{t('widgets.filters.apply')}</SubmitButton>
            {Object.keys(applied(props.values)).length > 0 && (
                <Button
                    type="button"
                    variant="ghost"
                    className="h-control"
                    onClick={() => visit(props.dashboard, {}, () => setResetCount((count) => count + 1))}
                >
                    {t('widgets.filters.reset')}
                </Button>
            )}
        </FiltersForm>
    );
}

// The filters behind a button, in a popover or a phone's sheet, which closes once they apply.
export function DashboardFilterTrigger(props: Props) {
    const t = useTranslator();
    const phone = useIsBelow('sm');
    const [open, setOpen] = useState(false);
    const active = Object.keys(applied(props.values)).length;
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <Popover presentation={phone ? 'sheet' : 'popover'} open={open} onOpenChange={setOpen}>
                <PopoverTrigger render={<FilterButton count={active} className="self-start" />} />
                <PopoverContent align="start" className="responsive-dialog w-80 max-w-(--available-width) p-4">
                    <div className="flex items-center justify-between gap-2">
                        <PopoverTitle className="text-section-title">{t('table.filters.label')}</PopoverTitle>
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
    const store = useFormStore({
        components: form.components,
        operation: 'create',
        record: values as ResourceRecord,
        errors,
    });
    const fields = (
        <FormRenderer
            store={store}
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
            className={inline ? FILTERS_ROW : undefined}
            onSubmit={(event) => {
                event.preventDefault();
                visit(dashboard, applied(store.getSnapshot().submitted), onApplied);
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
