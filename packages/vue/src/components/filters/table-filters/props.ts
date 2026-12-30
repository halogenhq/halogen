import type { FilterForm, FiltersLayout, FilterValue, Table } from '@halogenhq/core';
import { isBuiltinFilter, type FilterLabels, type FilterOf } from '@halogenhq/core/filters';
import type { Filter } from '@halogenhq/core';
import type { FormQueryFilter } from '@/components/filters/form-filter/filter';

export type FiltersTable = Pick<
    Table,
    | 'filters'
    | 'filtersFormColumns'
    | 'filtersFormSchema'
    | 'filtersFormWidth'
    | 'filtersFormMaxHeight'
    | 'deferFilters'
>;

export type FiltersProps = {
    table: FiltersTable;
    layout: FiltersLayout;
    // The `filter[..]` values that the list applied, by filter name.
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    // What the applied filters' forms hold, by filter name.
    forms?: Record<string, FilterForm>;
    // A relationship filter searches its options under it.
    optionsUrl: string;
    onApply: (values: Record<string, FilterValue>) => void;
    onReset: () => void;
};

export function hasForm(filter: FilterOf<'QueryFilter'>): filter is FormQueryFilter {
    return filter.form !== undefined;
}

// A live list waits for the user to stop writing a rule or a form's field.
export function isWritten(filter: Filter) {
    if (!isBuiltinFilter(filter)) return false;
    return filter.component === 'QueryBuilder' || (filter.component === 'QueryFilter' && hasForm(filter));
}
