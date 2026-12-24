import type { Column, ListLayout, SortLevel, Table, TableLayout } from '@halogenhq/core';

// When the table has a column to show or hide.
export type ColumnManagerProps = {
    layout: TableLayout;
    // Pinning a column keeps the width it renders at.
    measure: (id: string) => number | undefined;
    // The table keeps the column that names each row after the pinned ones while the viewer doesn't pin it.
    title?: string;
    onLayout: (layout: TableLayout) => void;
};

export type DisplayProps = {
    table: Table;
    // The columns that the viewer shows, of which the sortable ones sort the list.
    columns: Column[];
    // In turn.
    sort: SortLevel[];
    // None for the rows.
    listLayout?: ListLayout;
    // Whether the table offers another layout.
    hasLayouts: boolean;
    group: SortLevel | null;
    columnManager?: ColumnManagerProps;
    // As the query string writes it (`-name` descending), or the default sort without one.
    onSort: (sort: string | undefined) => void;
    onListLayout: (layout: ListLayout | undefined) => void;
    onGroup: (group: SortLevel | null) => void;
};
