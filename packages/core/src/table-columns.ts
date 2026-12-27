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

const LAZY = ['TextColumn', 'ImageColumn', 'SparklineColumn'] as const satisfies readonly BuiltinColumn['component'][];

// A column whose values may arrive after the rows: one of `LAZY` or a host's.
export type LazyColumn = Extract<BuiltinColumn, { component: (typeof LAZY)[number] }> | CustomColumn;

// The list's page asks for a lazy column's values once its table shows.
export function isLazyColumn(column: Column): column is LazyColumn & { lazy: true } {
    const mayWait = (LAZY as readonly string[]).includes(column.component) || isCustomColumn(column);
    return mayWait && (column as LazyColumn).lazy === true;
}
