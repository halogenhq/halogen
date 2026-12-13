import type { Column, TableQuery } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import {
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
    columnVisibilityFeature,
    rowSelectionFeature,
    rowSortingFeature,
    tableFeatures,
} from '@tanstack/react-table';

/**
 * The TanStack features of a list's table, whose server sorts, searches and pages its records: the rows' sort and
 * selection, and the columns' visibility, order, pins and widths.
 */
export const listFeatures = tableFeatures({
    rowSortingFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
});

export type ListFeatures = typeof listFeatures;

/**
 * What a client-side table adds to a list's table once its chunk loads: its features, which sort and search its records
 * in the browser, and the options and state of those features for its columns and query.
 */
export type ClientTable = {
    features: ListFeatures;
    table: (columns: Column[], query: TableQuery) => { options: object; state: object };
    /** Update the list's URL and query prop without requesting records from the server. */
    sort: (base: string, params: ListParams, sort: string | undefined) => void;
    search: (base: string, params: ListParams, searches: Record<string, string>) => void;
};
