import { isBuiltin, shownComponents, shownFields, type Form, type FormValues } from '@halogenhq/core';
import { ControlPlaceholder, RangeFieldPlaceholder } from '@/components/form/field-placeholder';
import { FilterButton } from '@/components/patterns/filter-button';
import { Field } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// The row that the filters draw under the page header's title.
export const FILTERS_ROW = 'flex min-w-0 flex-wrap items-end gap-x-field-x gap-y-field';

// An empty filter is left out of the query string, so that its default holds.
export function applied(values: FormValues): FormValues {
    return Object.fromEntries(
        Object.entries(values).filter(
            ([, value]) => value !== null && value !== '' && !(Array.isArray(value) && value.length === 0),
        ),
    );
}

// Each filter's label over its control's place, then the buttons' places, so that the widgets under the row stay where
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
                {shownComponents(filters.components, 'create').map((component) =>
                    isBuiltin(component) && component.component === 'DateRangePicker' ? (
                        <div key={component.label} className="max-w-full min-w-column">
                            <RangeFieldPlaceholder component={component} />
                        </div>
                    ) : (
                        shownFields([component])
                            .filter((field) => field.component !== 'Hidden')
                            .map((field) => (
                                <Field key={field.name} className="w-auto max-w-full min-w-column">
                                    <span className="flex min-h-5 items-center text-sm font-medium">{field.label}</span>
                                    <ControlPlaceholder />
                                </Field>
                            ))
                    ),
                )}
            </div>
            <div className="flex flex-none gap-2">
                {buttons.map((label) => (
                    <Skeleton key={label} className="h-control border border-transparent px-2.5 text-sm font-medium">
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
