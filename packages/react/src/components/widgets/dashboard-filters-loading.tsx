import { shownComponents, shownFields, type Form, type FormValues } from '@halogenhq/core';
import { LabelledPlaceholder } from '@/components/form/field-placeholder';
import { FilterButton } from '@/components/patterns/filter-button';
import { Field } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// The line that the filters draw beside the page header's title, or under it. Each label stands in its control, or before
// one that has no place for it, so that the line is as high as a button, and a message under a control takes a line of
// its own.
export const FILTERS_ROW =
    'flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2 [&_[data-halogen-field]>[data-slot=field-label]]:shrink-0 [&_[data-slot=field-error]]:basis-full [&_[data-slot=field-set]>legend]:sr-only [&_[data-slot=field]]:w-auto [&_[data-slot=field]]:flex-row [&_[data-slot=field]]:flex-wrap [&_[data-slot=field]]:items-center [&_[data-slot=field]>*]:w-auto [&_[data-halogen-field=DateTimePicker]]:flex-row [&_[data-halogen-field=DateTimePicker]]:flex-wrap [&_[data-halogen-field=DateTimePicker]]:items-center [&_[data-slot=input-group]]:w-auto [&_[data-slot=input-group]]:max-w-none [&_[data-slot=input-group-control]]:w-27 [&_[data-slot=input-group-control]]:flex-none max-md:[&_[data-slot=input-group-control]]:w-32 [&_[data-slot=input-group-control][role=combobox]]:w-40 [&_[data-slot=select-trigger]]:w-auto! [&_[data-slot=select-trigger]]:max-w-full [&_[data-slot=select-trigger]]:min-w-40';

// An empty filter is left out of the query string, so that its default holds.
export function applied(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}

// Each filter's label in its control's place, then the buttons' places, so that the widgets under the row stay where
// they are as the filters take it.
export function DashboardFiltersLoading({ filters, values }: { filters: Form; values: FormValues }) {
    const t = useTranslator();
    const buttons = [t('widgets.filters.apply')];
    if (Object.keys(applied(values)).length > 0) buttons.push(t('widgets.filters.reset'));
    return (
        <div
            role="status"
            aria-label={t('widgets.loading', { heading: t('widgets.filters.label') })}
            className={FILTERS_ROW}
        >
            <div className={FILTERS_ROW}>
                {shownFields(shownComponents(filters.components, 'create'))
                    .filter((field) => field.component !== 'Hidden')
                    .map((field) => (
                        <Field key={field.name}>
                            <LabelledPlaceholder label={field.label} />
                        </Field>
                    ))}
            </div>
            <div className="flex flex-none gap-2">
                {buttons.map((label) => (
                    <Skeleton key={label} className="h-8 border border-transparent px-2.5 text-sm font-medium">
                        <span className="invisible">{label}</span>
                    </Skeleton>
                ))}
            </div>
        </div>
    );
}

export function DashboardFilterTriggerLoading({ values }: { values: FormValues }) {
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <FilterButton count={Object.keys(applied(values)).length} disabled className="self-start" />
        </div>
    );
}
