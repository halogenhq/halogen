import { isBuiltinColumn } from './components';
import type { BuiltinColumn, Column, CustomColumn } from './contract.gen';

const EDITABLE = [
    'ToggleColumn',
    'CheckboxColumn',
    'SelectColumn',
    'TextInputColumn',
] as const satisfies readonly BuiltinColumn['component'][];

type EditableColumn = Extract<BuiltinColumn, { component: (typeof EDITABLE)[number] }>;

// An editable cell holds no link and takes its own clicks.
export function isEditableColumn(column: Column): column is EditableColumn {
    return (EDITABLE as readonly string[]).includes(column.component);
}

export function isCustomColumn(column: Column): column is CustomColumn {
    return !isBuiltinColumn(column) && column.custom === 'column';
}

// A column whose values may arrive after the rows: a text column or a host's.
export type LazyColumn = Extract<BuiltinColumn, { component: 'TextColumn' }> | CustomColumn;

// The list's page asks for a lazy column's values once its table shows.
export function isLazyColumn(column: Column): column is LazyColumn & { lazy: true } {
    return (column.component === 'TextColumn' || isCustomColumn(column)) && (column as LazyColumn).lazy === true;
}
