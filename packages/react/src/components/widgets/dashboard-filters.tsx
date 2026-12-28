import { type Dashboard, type FormValues, type OptionLabels, type ResourceRecord } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import { FormRenderer } from '@/components/form/form-renderer';
import { FilterButton } from '@/components/patterns/filter-button';
import { useIsPageHeader } from '@/components/patterns/page-header';
import { SubmitButton } from '@/components/submit-button';
import { Button } from '@/components/patterns/button';
import { FieldGroup } from '@/components/ui/field';
import { Popover, PopoverContent, PopoverTitle, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useFormStore } from '@/hooks/use-form-store';
import { useTranslator } from '@/lib/i18n';

type Props = {
    dashboard: Dashboard;
    // Validated, or the request's own values when they are invalid.
    values: FormValues;
    errors: Record<string, string>;
    optionLabels?: OptionLabels;
};

// The line that the filters draw beside the page header's title, or under it. Each label stands in its control, or before
// one that has no place for it, so that the line is as high as a button, and a message under a control takes a line of
// its own.
const FILTERS_ROW =
    'flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2 [&_[data-halogen-field]>[data-slot=field-label]]:shrink-0 [&_[data-slot=field-error]]:basis-full [&_[data-slot=field-set]>legend]:sr-only [&_[data-slot=field]]:w-auto [&_[data-slot=field]]:flex-row [&_[data-slot=field]]:flex-wrap [&_[data-slot=field]]:items-center [&_[data-slot=field]>*]:w-auto [&_[data-halogen-field=DateTimePicker]]:flex-row [&_[data-halogen-field=DateTimePicker]]:flex-wrap [&_[data-halogen-field=DateTimePicker]]:items-center [&_[data-slot=input-group]]:w-auto [&_[data-slot=input-group]]:max-w-none [&_[data-slot=input-group-control]]:w-27 [&_[data-slot=input-group-control]]:flex-none max-md:[&_[data-slot=input-group-control]]:w-32 [&_[data-slot=input-group-control][role=combobox]]:w-40 [&_[data-slot=select-trigger]]:w-auto! [&_[data-slot=select-trigger]]:max-w-full [&_[data-slot=select-trigger]]:min-w-40';

// An empty filter is left out of the query string, so that its default holds.
function applied(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}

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
    const size = useIsPageHeader() ? 'lg' : 'default';
    const [open, setOpen] = useState(false);
    const active = Object.keys(applied(props.values)).length;
    return (
        // The tools that arrange the dashboard take its place on a phone.
        <div className="flex min-w-0 flex-col gap-2 max-sm:has-[~[data-customizing]]:hidden">
            <Popover presentation={phone ? 'sheet' : 'popover'} open={open} onOpenChange={setOpen}>
                <PopoverTrigger render={<FilterButton count={active} size={size} className="self-start" />} />
                <PopoverContent align="start" className="responsive-dialog w-80 max-w-(--available-width) p-4">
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
                        <Button type="submit" className="self-end">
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
