import type { FilterForm, FiltersLayout, FilterValue, Table } from '@halogenhq/core';
import type { FilterLabels } from '@halogenhq/core/filters';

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
